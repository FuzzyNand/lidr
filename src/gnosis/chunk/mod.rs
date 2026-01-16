pub mod service;

use bytes::Bytes;
use std::io;
use std::pin::Pin;
use std::task::{Context, Poll};
use tokio::fs::File;
use tokio::io::{AsyncRead, ReadBuf};
use tokio_stream::{Stream, StreamExt};

const MIN_CHUNK_SIZE: u64 = 8 * 1024 * 1024; 
const MAX_CHUNK_SIZE: u64 = 100 * 1024 * 1024; 
const MAX_PARTS: u64 = 9000; 


fn calculate_chunk_size(file_size: u64) -> u64 {
    if file_size <= MAX_CHUNK_SIZE {
        
        return file_size;
    }

    
    let calculated = (file_size + MAX_PARTS - 1) / MAX_PARTS;

    calculated.clamp(MIN_CHUNK_SIZE, MAX_CHUNK_SIZE)
}


pub struct FileChunkStream {
    file: File,
    chunk_size: u64,
    remaining: u64,
    offset: u64,
}

impl FileChunkStream {
    
    pub async fn new(path: impl AsRef<std::path::Path>) -> io::Result<Self> {
        let file = File::open(path).await?;
        let metadata = file.metadata().await?;
        let file_size = metadata.len();

        let chunk_size = calculate_chunk_size(file_size);

        Ok(Self {
            file,
            chunk_size,
            remaining: file_size,
            offset: 0,
        })
    }

    
    pub async fn with_fixed_chunk_size(
        path: impl AsRef<std::path::Path>,
        chunk_size: u64,
    ) -> io::Result<Self> {
        let file = File::open(path).await?;
        let file_size = file.metadata().await?.len();

        Ok(Self {
            file,
            chunk_size: chunk_size.max(MIN_CHUNK_SIZE),
            remaining: file_size,
            offset: 0,
        })
    }
}

impl Stream for FileChunkStream {
    type Item = io::Result<(Bytes, u64)>; 

    fn poll_next(mut self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        if self.remaining == 0 {
            return Poll::Ready(None);
        }

        let this = &mut *self;
        let read_size = this.chunk_size.min(this.remaining) as usize;

        let mut buffer = vec![0u8; read_size];
        let mut read_buf = ReadBuf::new(&mut buffer);

        match Pin::new(&mut this.file).poll_read(cx, &mut read_buf) {
            Poll::Ready(Ok(())) => {
                let bytes_read = read_buf.filled().len();
                if bytes_read == 0 {
                    return Poll::Ready(Some(Err(io::Error::new(
                        io::ErrorKind::UnexpectedEof,
                        "file ended prematurely",
                    ))));
                }

                let chunk = Bytes::from(buffer[..bytes_read].to_vec());
                let current_offset = this.offset;

                this.offset += bytes_read as u64;
                this.remaining -= bytes_read as u64;

                Poll::Ready(Some(Ok((chunk, current_offset))))
            }
            Poll::Ready(Err(e)) => Poll::Ready(Some(Err(e))),
            Poll::Pending => Poll::Pending,
        }
    }
}


#[tokio::main]
async fn main() -> io::Result<()> {
    let mut stream = FileChunkStream::new("huge_file.bin").await?;

    while let Some(result) = stream.next().await {
        let (chunk, offset) = result?;
        println!("Получили чанк: {} байт, offset = {}", chunk.len(), offset);

        
        
    }

    println!("Файл полностью прочитан по чанкам");
    Ok(())
}
