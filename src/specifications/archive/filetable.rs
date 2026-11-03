//  FILETABLE.rs
//    by Lut99
//
//  Description:
//!   Defines the filetable for the archive format.
//

use std::collections::HashMap;
use std::io::{Read, Seek, SeekFrom};

use thiserror::Error;


/***** CONSTANTS *****/
/// Magic bytes for the Archive.
pub const MAGIC_BYTES: [u8; 4] = [0x15, 0x11, 0x19, 0x99];





/***** ERRORS *****/
/// Defines errors relating to [`EntryType`].
#[derive(Debug, Error)]
#[error("Unknown file table entry type byte 0x{byte:02x}")]
pub struct EntryTypeError {
    byte: u8,
}





/// Defines errors relating to the [`FileTable`].
#[derive(Debug, Error)]
pub enum Error {
    #[error("Filetable {what:?} is corrupt: files {file1:?} and {file2:?} overlap")]
    Corrupt { what: String, file1: String, file2: String },
    #[error("{what}:{pos}: Expected a single byte with filetable entry type")]
    EntryTypeNotFound { what: String, pos: u64 },
    #[error("{what}:{pos}: Expected eight bytes of file address")]
    FileAddressNotFound { what: String, pos: u64 },
    #[error("{what}:4: Expected eight bytes with file count after magic bytes")]
    FileCountNotFound { what: String },
    #[error("{what}:4: File count is too high for your machine (your machine as address of {got} bytes)")]
    FileCountOverflow { what: String, got: usize },
    #[error("{what}:{pos}: Expected {expected} bytes of filename")]
    FilenameNotFound { what: String, pos: u64, expected: usize },
    #[error("{what}:{pos}: Filename is not valid UTF-8")]
    FilenameNotUtf8 {
        what: String,
        pos:  u64,
        #[source]
        err:  std::string::FromUtf8Error,
    },
    #[error("{what}:{pos}: Expected four bytes with filename length")]
    FilenameLenNotFound { what: String, pos: u64 },
    #[error("{what}:{pos}: Expected eight bytes of file length")]
    FileLenNotFound { what: String, pos: u64 },
    #[error("{what}:{pos}: Expected eight bytes of jump address")]
    JumpAddressNotFound { what: String, pos: u64 },
    #[error("{what}:0: Likely not an Archive (expected it to start with magic bytes)")]
    MagicBytesNotFound { what: String },
    #[error("Failed to read reader {what:?}")]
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
    #[error("{what}:{pos}: {err}")]
    UnknownEntryType {
        what: String,
        pos:  u64,
        #[source]
        err:  EntryTypeError,
    },
}




/***** HELPERS *****/
/// Define file table entry node types.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum EntryType {
    /// It's a filename.
    Filename,
    /// It's a jump to another place in the file.
    Jump,
}
impl TryFrom<u8> for EntryType {
    type Error = EntryTypeError;

    #[inline]
    fn try_from(value: u8) -> Result<Self, Self::Error> {
        match value {
            0 => Ok(Self::Filename),
            1 => Ok(Self::Jump),
            byte => Err(EntryTypeError { byte }),
        }
    }
}
impl From<EntryType> for u8 {
    #[inline]
    fn from(value: EntryType) -> Self {
        match value {
            EntryType::Filename => 0,
            EntryType::Jump => 1,
        }
    }
}





/***** ITERATORS *****/
/// Helper type that combines the name of a file with its location.
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FileInfo<'a> {
    /// The name of the file, as a 'str' reference.
    pub name: &'a str,
    /// The address of the file in the archive.
    pub addr: u64,
    /// The length of the file in the archive.
    pub len:  u64,
}



/// Iterator returned by [`FileTable::names()`].
pub type Names<'a> = std::collections::hash_map::Keys<'a, String, FileLoc>;

/// Iterator returned by [`FileTable::infos()`].
pub type Infos<'a> = std::iter::Map<std::collections::hash_map::Iter<'a, String, FileLoc>, fn((&'a String, &'a FileLoc)) -> FileInfo<'a>>;





/***** AUXILLARY *****/
/// Internally used struct for combining addresses and lengths in the filetable.
#[doc(hidden)]
#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct FileLoc {
    pub addr: u64,
    pub len:  u64,
}





/***** LIBRARY *****/
/// Defines the filetable for the archive format.
pub struct FileTable {
    /// All of the files in the table.
    locs: HashMap<String, FileLoc>,
}

// Constructors
impl FileTable {
    /// Creates a new, empty FileTable for you to populate.
    #[inline]
    pub fn new() -> Self { Self { locs: HashMap::new() } }

    /// Reads the filetable from the given reader.
    ///
    /// # Arguments
    /// - `what`: Some kind of description of what we're reading. Used for debugging only.
    /// - `reader`: The reader to read the filetable from.
    ///   Note that the reader is _not_ consumed; instead, the filetable can tell you how to read
    ///   the remainder of it.
    ///
    /// # Returns
    /// A parsed FileTable.
    pub fn from_reader(what: &str, reader: &mut (impl Seek + Read)) -> Result<Self, Error> {
        if let Err(err) = reader.seek(SeekFrom::Start(0)) {
            return Err(Error::Seek { what: what.into(), err });
        }
        let mut fourbytes: [u8; 4] = [0; 4];
        let mut eightbytes: [u8; 8] = [0; 8];

        // First, expect the magic bytes
        if reader.read(&mut fourbytes).map_err(|err| Error::Read { what: what.into(), err })? < 4 {
            return Err(Error::MagicBytesNotFound { what: what.into() });
        }
        if fourbytes != MAGIC_BYTES {
            return Err(Error::MagicBytesNotFound { what: what.into() });
        }

        // Read how many files there are
        if reader.read(&mut eightbytes).map_err(|err| Error::Read { what: what.into(), err })? < 8 {
            return Err(Error::FileCountNotFound { what: what.into() });
        }
        let filecount: u64 = u64::from_le_bytes(eightbytes);
        let filecount: usize = if filecount <= usize::MAX as u64 {
            filecount as usize
        } else {
            return Err(Error::FileCountOverflow { what: what.into(), got: std::mem::size_of::<usize>() });
        };

        // Read the filetable...
        let mut locs: HashMap<String, FileLoc> = HashMap::with_capacity(filecount);
        let mut pos: u64 = 12;
        while locs.len() < filecount {
            // Read entry type byte
            let mut entry: u8 = 0;
            if reader.read(std::slice::from_mut(&mut entry)).map_err(|err| Error::Read { what: what.into(), err })? < 1 {
                return Err(Error::EntryTypeNotFound { what: what.into(), pos });
            }
            let entry = EntryType::try_from(entry).map_err(|err| Error::UnknownEntryType { what: what.into(), pos, err })?;
            pos += 1;

            // Match the entry type
            match entry {
                EntryType::Filename => {
                    // Read the four bytes of file name length
                    if reader.read(&mut fourbytes).map_err(|err| Error::Read { what: what.into(), err })? < 4 {
                        return Err(Error::FilenameLenNotFound { what: what.into(), pos });
                    }
                    let filename_len: usize = u32::from_le_bytes(fourbytes) as usize;
                    pos += 4;

                    // Then read those many bytes as filename length
                    let mut filename: Vec<u8> = vec![0; filename_len];
                    if reader.read(&mut filename).map_err(|err| Error::Read { what: what.into(), err })? < filename_len {
                        return Err(Error::FilenameNotFound { what: what.into(), pos, expected: filename_len });
                    }
                    let filename: String = String::from_utf8(filename).map_err(|err| Error::FilenameNotUtf8 { what: what.into(), pos, err })?;
                    pos += filename_len as u64;

                    // Read the address of where to find the file
                    if reader.read(&mut eightbytes).map_err(|err| Error::Read { what: what.into(), err })? < 8 {
                        return Err(Error::FileAddressNotFound { what: what.into(), pos });
                    }
                    let fileaddr: u64 = u64::from_le_bytes(eightbytes);
                    pos += 8;

                    // Finally the length of the file
                    if reader.read(&mut eightbytes).map_err(|err| Error::Read { what: what.into(), err })? < 8 {
                        return Err(Error::FileLenNotFound { what: what.into(), pos });
                    }
                    let filelen: u64 = u64::from_le_bytes(eightbytes);
                    pos += 8;

                    // Insert it
                    locs.insert(filename, FileLoc { addr: fileaddr, len: filelen });
                },

                EntryType::Jump => {
                    // Read the next address' entry
                    if reader.read(&mut eightbytes).map_err(|err| Error::Read { what: what.into(), err })? < 8 {
                        return Err(Error::JumpAddressNotFound { what: what.into(), pos });
                    }
                    let jumpaddr: u64 = u64::from_le_bytes(eightbytes);
                    reader.seek(SeekFrom::Start(jumpaddr)).map_err(|err| Error::Seek { what: what.into(), err })?;
                    pos = jumpaddr;
                },
            }
        }

        // Check if the table makes sense
        let res = Self { locs };
        res.assert_not_corrupt(what)?;

        // OK, return self
        Ok(res)
    }
}

// Table
impl FileTable {
    /// Returns the location of the given file, if any.
    ///
    /// # Arguments
    /// - `name`: The name of the file who's information to get.
    ///
    /// # Returns
    /// A [`FileLoc`] describing file information, or else [`None`] if no file with `name` was in
    /// the table.
    #[inline]
    pub fn get(&self, name: impl AsRef<str>) -> Option<FileLoc> {
        #[inline(always)]
        fn _get(table: &FileTable, name: &str) -> Option<FileLoc> { table.locs.get(name).copied() }
        _get(self, name.as_ref())
    }
}

// Guarantees
impl FileTable {
    /// Guarantees that the FileTable is consistent (i.e., no overlap).
    ///
    /// # Arguments
    /// - `what`: Something describing this filetable. Used for debugging only.
    ///
    /// # Errors
    /// Only iff the table is corrupt, returns an error describing why.
    fn assert_not_corrupt(&self, what: &str) -> Result<(), Error> {
        // Get a subsequent list of all locs
        let mut locs: Vec<(&String, &FileLoc)> = self.locs.iter().collect();
        locs.sort_by_key(|(_, l)| l.addr);

        // If any overlap, it's corrupt!
        for [prev, loc] in locs.array_windows() {
            if prev.1.addr + prev.1.len > loc.1.addr {
                return Err(Error::Corrupt { what: what.into(), file1: prev.0.clone(), file2: loc.0.clone() });
            }
        }

        // It's all OK
        Ok(())
    }
}

// Properties
impl FileTable {
    /// Returns the number of files in this archive.
    #[inline]
    pub fn filecount(&self) -> usize { self.locs.len() }

    /// Returns whether there are any files in this archive.
    #[inline]
    pub fn is_empty(&self) -> bool { self.filecount() == 0 }
}

// Iterators
impl FileTable {
    /// Returns an iterator over all the names in the Archive.
    ///
    /// # Returns
    /// A [`Names`]-iterator yielding strings naming each file.
    #[inline]
    pub fn names(&self) -> Names<'_> { self.locs.keys() }

    /// Returns an iterator over file metadata.
    ///
    /// # Returns
    /// An [`Iter`]ator yielding [`FileInfo`] structs describing the file.
    #[inline]
    pub fn infos(&self) -> Infos<'_> { self.locs.iter().map(|(name, loc)| FileInfo { name, addr: loc.addr, len: loc.len }) }
}
