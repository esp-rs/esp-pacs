#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00..0x100 - Flash MMU table entry"]
    #[inline(always)]
    pub const fn entry(self, n: usize) -> ENTRY {
        #[allow(clippy::no_effect)]
        [(); 64][n];
        unsafe { <ENTRY>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x100 - Flash MMU table entry"]
    #[inline(always)]
    pub fn entry_iter(self) -> crate::ArrayIter<ENTRY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 64) }
    }
}
#[doc = "Flash MMU table entry\n\nRead-write, reset value `0`. Fields: [`R`](entry::R), [`W`](entry::W)."]
pub type ENTRY = crate::Reg<entry::ENTRY_SPEC>;
#[doc = "Flash MMU table entry"]
pub mod entry;
