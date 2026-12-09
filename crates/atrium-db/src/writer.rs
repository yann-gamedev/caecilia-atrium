//! Antrean transaksi tulis yang diproses oleh satu thread database.

use std::{io, sync::mpsc, thread};

use rusqlite::{Connection, Transaction, TransactionBehavior};
use thiserror::Error;
use tokio::sync::oneshot;

type Job = Box<dyn FnOnce(&mut Connection) + Send>;

/// Kegagalan menjalankan transaksi melalui writer.
#[derive(Debug, Error)]
pub enum WriteError {
    #[error(transparent)]
    Database(#[from] rusqlite::Error),
    #[error("Writer database tidak tersedia")]
    Unavailable,
}

/// Handle ke antrean writer. Clone handle ini untuk berbagi satu writer.
#[derive(Clone)]
pub struct Writer {
    jobs: mpsc::Sender<Job>,
}

impl Writer {
    /// Pindahkan koneksi yang telah dikonfigurasi ke thread writer.
    ///
    /// Thread menghabiskan antrean dan menutup koneksi setelah semua handle dilepas.
    ///
    /// # Errors
    /// Gagal jika sistem tidak dapat membuat thread.
    pub fn start(mut connection: Connection) -> io::Result<Self> {
        let (jobs, queue) = mpsc::channel::<Job>();
        thread::Builder::new()
            .name("atrium-db-writer".to_owned())
            .spawn(move || {
                for job in queue {
                    job(&mut connection);
                }
            })?;
        Ok(Self { jobs })
    }

    /// Antrekan satu transaksi IMMEDIATE dan tunggu hasil commit tanpa memblokir executor.
    ///
    /// Jika pemanggil berhenti menunggu, transaksi yang sudah masuk antrean tetap dijalankan.
    ///
    /// # Errors
    /// Mengembalikan error dari SQLite atau closure. Jika thread berhenti sebelum
    /// mengirim hasil, mengembalikan [`WriteError::Unavailable`].
    pub async fn write<T: Send + 'static>(
        &self,
        f: impl FnOnce(&Transaction<'_>) -> rusqlite::Result<T> + Send + 'static,
    ) -> Result<T, WriteError> {
        let (reply, result) = oneshot::channel();
        self.jobs
            .send(Box::new(move |connection| {
                let transaction_result = (|| {
                    let tx =
                        connection.transaction_with_behavior(TransactionBehavior::Immediate)?;
                    let value = f(&tx)?;
                    tx.commit()?;
                    Ok(value)
                })();
                let _ = reply.send(transaction_result);
            }))
            .map_err(|_| WriteError::Unavailable)?;
        result.await.map_err(|_| WriteError::Unavailable)?
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::repo::writer_test as queries;

    #[test]
    fn commits_one_thousand_writes_from_eight_tasks() {
        let directory = tempfile::tempdir().unwrap();
        let path = directory.path().join("writer.db");
        let connection = Connection::open(&path).unwrap();
        crate::repo::configure(&connection).unwrap();
        queries::create_table(&connection).unwrap();
        let writer = Writer::start(connection).unwrap();

        tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .build()
            .unwrap()
            .block_on(async {
                let mut tasks = Vec::new();
                for task in 0..8 {
                    let writer = writer.clone();
                    tasks.push(tokio::spawn(async move {
                        for offset in 0..125 {
                            let id = task * 125 + offset;
                            writer
                                .write(move |tx| queries::insert(tx, id))
                                .await
                                .unwrap();
                        }
                    }));
                }
                for task in tasks {
                    task.await.unwrap();
                }
            });

        let reader = Connection::open(path).unwrap();
        assert_eq!(queries::count(&reader).unwrap(), 1000);
    }

    #[test]
    fn rolls_back_failed_write_and_keeps_processing() {
        let connection = Connection::open_in_memory().unwrap();
        queries::create_table(&connection).unwrap();
        let writer = Writer::start(connection).unwrap();

        tokio::runtime::Builder::new_current_thread()
            .build()
            .unwrap()
            .block_on(async {
                let failed = writer
                    .write(|tx| {
                        queries::insert(tx, 1)?;
                        Err::<(), _>(rusqlite::Error::InvalidQuery)
                    })
                    .await;
                assert!(matches!(
                    failed,
                    Err(WriteError::Database(rusqlite::Error::InvalidQuery))
                ));
                assert_eq!(writer.write(|tx| queries::count(tx)).await.unwrap(), 0);

                writer.write(|tx| queries::insert(tx, 1)).await.unwrap();
                assert_eq!(writer.write(|tx| queries::count(tx)).await.unwrap(), 1);
            });
    }
}
