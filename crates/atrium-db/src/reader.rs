//! Pool koneksi pembaca SQLite dan handle database yang dapat dibagikan.

use std::{
    panic::{AssertUnwindSafe, catch_unwind, resume_unwind},
    sync::{Arc, Mutex},
};

use rusqlite::Connection;
use thiserror::Error;
use tokio::{
    sync::Semaphore,
    task::{JoinError, spawn_blocking},
};

use crate::{repo, writer::Writer};

const READER_COUNT: usize = 2;

/// Kegagalan menjalankan pembacaan melalui pool.
#[derive(Debug, Error)]
pub enum ReadError {
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error("Pool pembaca database tidak tersedia")]
    Unavailable,
    #[error("Task pembaca database gagal")]
    Task(#[from] JoinError),
}

struct ReaderPool {
    connections: Mutex<Vec<Connection>>,
    permits: Arc<Semaphore>,
}

/// Handle database. Setiap clone berbagi antrean writer dan dua koneksi reader.
#[derive(Clone)]
pub struct Db {
    writer: Writer,
    readers: Arc<ReaderPool>,
}

impl Db {
    /// Gabungkan writer dan dua koneksi yang sudah dikonfigurasi untuk database yang sama.
    ///
    /// # Errors
    /// Gagal jika SQLite tidak dapat mengaktifkan mode query-only pada reader.
    pub fn new(writer: Writer, readers: [Connection; READER_COUNT]) -> rusqlite::Result<Self> {
        for reader in &readers {
            repo::restrict_reader(reader)?;
        }
        Ok(Self {
            writer,
            readers: Arc::new(ReaderPool {
                connections: Mutex::new(Vec::from(readers)),
                permits: Arc::new(Semaphore::new(READER_COUNT)),
            }),
        })
    }

    /// Akses antrean yang menjalankan transaksi tulis.
    pub fn writer(&self) -> &Writer {
        &self.writer
    }

    /// Tunggu koneksi kosong, lalu jalankan query di thread blocking Tokio.
    ///
    /// Jika pemanggil berhenti menunggu setelah query dijadwalkan, slot tetap
    /// terpakai sampai koneksi dikembalikan.
    ///
    /// # Errors
    /// Mengembalikan error dari SQLite, pool, atau task blocking.
    pub async fn read<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Connection) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, ReadError> {
        let readers = Arc::clone(&self.readers);
        let permit = Arc::clone(&readers.permits)
            .acquire_owned()
            .await
            .map_err(|_| ReadError::Unavailable)?;
        spawn_blocking(move || {
            let _permit = permit;
            let connection = readers
                .connections
                .lock()
                .map_err(|_| ReadError::Unavailable)?
                .pop()
                .ok_or(ReadError::Unavailable)?;
            // Kembalikan koneksi sebelum permit lepas, termasuk saat callback panic.
            let result = catch_unwind(AssertUnwindSafe(|| f(&connection)));
            readers
                .connections
                .lock()
                .map_err(|_| ReadError::Unavailable)?
                .push(connection);
            match result {
                Ok(result) => result.map_err(ReadError::from),
                Err(payload) => resume_unwind(payload),
            }
        })
        .await?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{connection::open_encrypted, repo::writer_test as queries};
    use std::{sync::mpsc, thread, time::Duration};
    use tokio::{runtime::Builder, sync::oneshot, time::timeout};

    const WAIT: Duration = Duration::from_secs(5);

    fn test_database() -> (tempfile::TempDir, Db) {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("readers.db");
        let key = [7; 32];
        let writer = open_encrypted(&path, &key).unwrap();
        queries::create_table(&writer).unwrap();
        let readers = std::array::from_fn(|_| open_encrypted(&path, &key).unwrap());
        (
            directory,
            Db::new(Writer::start(writer).unwrap(), readers).unwrap(),
        )
    }

    #[test]
    fn reads_committed_snapshot_during_long_write() {
        let (_directory, db) = test_database();
        Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                let (entered, started) = oneshot::channel();
                let (commit, release) = mpsc::channel();
                let writing = tokio::spawn({
                    let db = db.clone();
                    async move {
                        db.writer()
                            .write(move |tx| {
                                queries::insert(tx, 1)?;
                                entered.send(()).unwrap();
                                thread::sleep(Duration::from_millis(500));
                                release.recv_timeout(WAIT).unwrap();
                                Ok(())
                            })
                            .await
                    }
                });
                timeout(WAIT, started).await.unwrap().unwrap();
                assert_eq!(
                    timeout(WAIT, db.read(queries::count))
                        .await
                        .unwrap()
                        .unwrap(),
                    0
                );
                commit.send(()).unwrap();
                timeout(WAIT, writing).await.unwrap().unwrap().unwrap();
                assert_eq!(db.read(queries::count).await.unwrap(), 1);
            });
    }

    #[test]
    fn extra_reads_queue_behind_two_active_readers() {
        let (_directory, db) = test_database();
        Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                let mut active = Vec::new();
                let mut releases = Vec::new();
                for _ in 0..2 {
                    let db = db.clone();
                    let (entered, started) = oneshot::channel();
                    let (release, wait) = mpsc::channel();
                    active.push(tokio::spawn(async move {
                        db.read(move |reader| {
                            entered.send(()).unwrap();
                            wait.recv_timeout(WAIT).unwrap();
                            queries::count(reader)
                        })
                        .await
                    }));
                    timeout(WAIT, started).await.unwrap().unwrap();
                    releases.push(release);
                }

                let mut queued = Vec::new();
                for _ in 0..4 {
                    let mut read = Box::pin(db.read(queries::count));
                    std::future::poll_fn(|cx| {
                        use std::{future::Future, task::Poll};
                        assert!(read.as_mut().poll(cx).is_pending());
                        Poll::Ready(())
                    })
                    .await;
                    queued.push(read);
                }
                for release in releases {
                    release.send(()).unwrap();
                }
                for read in active {
                    assert_eq!(timeout(WAIT, read).await.unwrap().unwrap().unwrap(), 0);
                }
                for read in queued {
                    assert_eq!(timeout(WAIT, read).await.unwrap().unwrap(), 0);
                }
            });
    }

    #[test]
    fn read_error_and_panic_leave_connection_available() {
        let (_directory, db) = test_database();
        Builder::new_current_thread()
            .enable_time()
            .build()
            .unwrap()
            .block_on(async {
                assert!(matches!(
                    db.read(|reader| queries::insert(reader, 1)).await,
                    Err(ReadError::Database(_))
                ));
                assert!(matches!(
                    db.read::<()>(|_| panic!("reader panic")).await,
                    Err(ReadError::Task(error)) if error.is_panic()
                ));
                assert_eq!(
                    timeout(WAIT, db.read(queries::count))
                        .await
                        .unwrap()
                        .unwrap(),
                    0
                );
                assert_eq!(db.readers.connections.lock().unwrap().len(), 2);
            });
    }
}
