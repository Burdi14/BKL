#[cfg(kmalloc_noprof)]
pub use crate::raw::__kmalloc_noprof as __kmalloc;

#[cfg(not(kmalloc_noprof))]
pub use crate::raw::__kmalloc;
