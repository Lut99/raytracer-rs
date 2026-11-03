//  FILE.rs
//    by Lut99
//
//  Description:
//!   Defines a file format for embedding a scene file with all of its dependencies in a single
//!   archive.
//!
//!   This archive can be separately compressed.
//

// Modules
pub mod filetable;

// Imports
use std::fs;
use std::io::{Read, Result as IResult, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use filetable::FileTable;
pub use filetable::MAGIC_BYTES;
use log::debug;
use thiserror::Error;


/***** ERRORS *****/
#[derive(Debug, Error)]
pub enum Error {
    #[error("File {name:?} not found in archive {what:?}")]
    FileNotFound { what: String, name: String },
    #[error("Failed to open file {path:?}")]
    FileOpen {
        path: PathBuf,
        #[source]
        err:  std::io::Error,
    },
    #[error("{0}")]
    FileTableRead(#[from] filetable::Error),
    #[error("Failed to read {what:?}")]
    Read {
        what: String,
        #[source]
        err:  std::io::Error,
    },
    #[error("Failed to seek in {what:?}")]
    Seek {
        what: String,
        #[source]
        err:  std::io::Error,
    },
}





/***** LIBRARY *****/
/// Defines a handle to a single file in the archive.
pub struct File<'a, R> {
    /// The parent archive's handle.
    handle: &'a mut R,
    /// The offset of the file we represent.
    addr:   u64,
    /// The length of the file we represent.
    len:    u64,
    /// Shadows the handle's current stream position for efficiency and simplicity.
    pos:    u64,
}

// Constructors
impl<'a, R> File<'a, R> {
    #[inline]
    const fn new(handle: &'a mut R, addr: u64, len: u64) -> Self { Self { handle, addr, len, pos: 0 } }
}

// IO
impl<'a, R: Read> Read for File<'a, R> {
    #[inline]
    fn read(&mut self, buf: &mut [u8]) -> IResult<usize> {
        // See how much there is to read
        let filerem = self.len.saturating_sub(self.pos);
        let rem = filerem.min(buf.len() as u64);

        // Quit if there is nothing to do
        if rem == 0 {
            return Ok(0);
        }

        // Else, do a read of the remaining buffer length
        self.handle.read(&mut buf[..rem as usize])
    }
}
impl<'a, R: Seek> Seek for File<'a, R> {
    #[inline]
    fn seek(&mut self, pos: SeekFrom) -> IResult<u64> {
        // Quick-release clause; stop if we're just checking
        if let SeekFrom::Current(0) = pos {
            return Ok(self.pos);
        }

        // Compute the new position as absolute
        self.pos = match pos {
            SeekFrom::Start(s) => s,
            SeekFrom::Current(c) => {
                let pos: i64 = self.pos as i64 + c;
                if pos < 0 as i64 {
                    return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
                }
                pos as u64
            },
            SeekFrom::End(e) => {
                let pos: i64 = self.len as i64 + e;
                if pos < 0 as i64 {
                    return Err(std::io::Error::from(std::io::ErrorKind::InvalidInput));
                }
                pos as u64
            },
        };

        // Then apply it absolutely
        self.handle.seek(SeekFrom::Start(self.addr + self.pos))
    }
}



/// Defines a reader for the archive.
pub struct Archive<R> {
    // Source
    /// The handle we're reading from.
    reader: R,
    /// Source of the handle, for debugging.
    what:   String,

    // In-memory
    /// The filetable we've loaded that maps entries to where to find them.
    table: FileTable,
}

// Constructors
impl<R: Read + Seek> Archive<R> {
    /// Constructor for the Archive that consumes a given reader.
    ///
    /// Note that the reader must be [`Seek`]able in addition to just [`Read`]able. It will always
    /// read from the start of the reader.
    ///
    /// # Arguments
    /// - `what`: A debug description of what we're reading; e.g., a file path or a name of the
    ///   buffer.
    /// - `reader`: The [`Seek`]able [`Read`]er to read the archive from.
    ///
    /// # Returns
    /// A new Archive that can be used to open and load files.
    ///
    /// # Errors
    /// This function can error if we failed to read from the `reader` or if the `reader` was not a
    /// valid Archive.
    pub fn open(what: String, mut reader: R) -> Result<Self, Error> {
        // Parse the filetable
        let table = FileTable::from_reader(&what, &mut reader)?;

        // Build self
        Ok(Self { reader, what, table })
    }
}
impl Archive<fs::File> {
    /// Constructor for the Archive that opens it from a path.
    ///
    /// The source is automatically set to the file's path.
    ///
    /// # Arguments
    /// - `path`: The path to the file to open.
    ///
    /// # Returns
    /// A new Archive that can be used to open and load files in the given file.
    ///
    /// # Errors
    /// This function errors if it failed to find the file or if [`Archive::new()`] would fail.
    #[inline]
    pub fn from_path(path: impl AsRef<Path>) -> Result<Self, Error> {
        #[inline(always)]
        fn _from_path(path: &Path) -> Result<Archive<fs::File>, Error> {
            // Open the file normally
            debug!("Opening file {path:?} as an Archive file");
            let handle = fs::File::open(path).map_err(|err| Error::FileOpen { path: path.into(), err })?;

            // Open as a reader
            Archive::open(path.to_string_lossy().into(), handle)
        }
        _from_path(path.as_ref())
    }
}

// Files
impl<R: Seek> Archive<R> {
    /// Returns a [`File`]-handle to a file internal to the Archive.
    ///
    /// # Arguments
    /// - `name`: The name of the file to return a handle to.
    ///
    /// # Returns
    /// A [`File`] object representing the handle.
    #[inline]
    pub fn handle(&mut self, name: impl AsRef<str>) -> Result<File<'_, R>, Error> {
        #[inline(always)]
        fn _handle<'a, R: Seek>(archive: &'a mut Archive<R>, name: &'_ str) -> Result<File<'a, R>, Error> {
            let fileloc = archive.table.get(name).ok_or_else(|| Error::FileNotFound { what: archive.what.clone(), name: name.into() })?;
            Ok(File::new(&mut archive.reader, fileloc.addr, fileloc.len))
        }
        _handle(self, name.as_ref())
    }
}

// Properties
impl<R> Archive<R> {
    /// Returns the number of files in this archive.
    #[inline]
    pub fn filecount(&self) -> usize { self.table.filecount() }

    /// Returns whether there are any files in this archive.
    #[inline]
    pub fn is_empty(&self) -> bool { self.table.is_empty() }
}

// Iterators
impl<R> Archive<R> {
    /// Returns an iterator over all the names in the Archive.
    ///
    /// # Returns
    /// A [`Names`]-iterator yielding strings naming each file.
    #[inline]
    pub fn names(&self) -> filetable::Names<'_> { self.table.names() }

    /// Returns an iterator over file metadata.
    ///
    /// # Returns
    /// An [`Iter`]ator yielding [`FileInfo`] structs describing the file.
    #[inline]
    pub fn infos(&self) -> filetable::Infos<'_> { self.table.infos() }
}
// impl<'a, R> IntoIterator for &'a Archive<R> {
//     type Item = FileInfo<'a>;
//     type IntoIter = Iter<'a>;

//     #[inline]
//     fn into_iter(self) -> Self::IntoIter { Iter(self.filetable.iter()) }
// }





/***** TESTS *****/
#[cfg(test)]
mod tests {
    use std::io::Cursor;

    use filetable::FileInfo;

    use super::*;

    #[test]
    fn test_archive_open() {
        let empty = b"\x15\x11\x19\x99\x00\x00\x00\x00\x00\x00\x00\x00";
        let archive = Archive::open("test1".into(), Cursor::new(empty.as_slice())).unwrap();
        assert!(archive.is_empty());

        let one = b"\x15\x11\x19\x99\x01\x00\x00\x00\x00\x00\x00\x00\x00\x0d\x00\x00\x00Hello, world!\x2e\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";
        let archive = Archive::open("test2".into(), Cursor::new(one.as_slice())).unwrap();
        assert_eq!(archive.filecount(), 1);
        assert_eq!(archive.infos().collect::<Vec<FileInfo>>(), vec![FileInfo { name: "Hello, world!", addr: 46, len: 0 }]);

        let two = b"\x15\x11\x19\x99\x02\x00\x00\x00\x00\x00\x00\x00\x00\x0d\x00\x00\x00Hello, world!\x2e\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x0b\x00\x00\x00Ciao, world\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";
        let archive = Archive::open("test3".into(), Cursor::new(two.as_slice())).unwrap();
        assert_eq!(archive.filecount(), 2);
        let mut files = archive.infos().collect::<Vec<FileInfo>>();
        files.sort_by(|i1, i2| i1.name.cmp(&i2.name));
        assert_eq!(files, vec![FileInfo { name: "Ciao, world", addr: 0, len: 0 }, FileInfo { name: "Hello, world!", addr: 46, len: 0 },]);

        let two_split = b"\x15\x11\x19\x99\x02\x00\x00\x00\x00\x00\x00\x00\x00\x0d\x00\x00\x00Hello, world!\x2e\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x01\x3e\x00\x00\x00\x00\x00\x00\x00GARBAGE\x00\x0b\x00\x00\x00Ciao, world\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00\x00";
        let archive = Archive::open("test4".into(), Cursor::new(two_split.as_slice())).unwrap();
        assert_eq!(archive.filecount(), 2);
        let mut files = archive.infos().collect::<Vec<FileInfo>>();
        files.sort_by(|i1, i2| i1.name.cmp(&i2.name));
        assert_eq!(files, vec![FileInfo { name: "Ciao, world", addr: 0, len: 0 }, FileInfo { name: "Hello, world!", addr: 46, len: 0 },]);
    }
}
