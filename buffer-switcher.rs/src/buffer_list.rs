use crate::pattern::Target;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct BufferId(pub(super) i64);

#[derive(Debug)]
pub(super) struct Buffer {
    pub(super) id: BufferId,
    pub(super) file: Target,
    pub(super) metadata: (i64,),
}

#[derive(Debug, Default)]
pub(super) struct BufferList(Vec<Buffer>);

impl<'a> IntoIterator for &'a BufferList {
    type Item = &'a Buffer;
    type IntoIter = std::slice::Iter<'a, Buffer>;

    fn into_iter(self) -> Self::IntoIter {
        self.0.iter()
    }
}

impl FromIterator<Buffer> for BufferList {
    fn from_iter<T: IntoIterator<Item = Buffer>>(iter: T) -> Self {
        Self(<_ as FromIterator<_>>::from_iter(iter))
    }
}
