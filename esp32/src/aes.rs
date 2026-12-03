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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn start(self) -> START {
        unsafe { <START>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn idle(self) -> IDLE {
        unsafe { <IDLE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x10..0x30 - "]
    #[inline(always)]
    pub const fn key(self, n: usize) -> KEY {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <KEY>::from_ptr(self.ptr.wrapping_add(16 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x30 - "]
    #[inline(always)]
    pub fn key_iter(self) -> crate::ArrayIter<KEY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 4, 8) }
    }
    #[doc = "0x30..0x40 - "]
    #[inline(always)]
    pub const fn text(self, n: usize) -> TEXT {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <TEXT>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x40 - "]
    #[inline(always)]
    pub fn text_iter(self) -> crate::ArrayIter<TEXT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 4) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn endian(self) -> ENDIAN {
        unsafe { <ENDIAN>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
}
#[doc = "Write-only, reset value `0`. Fields: [`W`](start::W)."]
pub type START = crate::Reg<start::START_SPEC>;
#[doc = ""]
pub mod start;
#[doc = "Read-only, reset value `0`. Fields: [`R`](idle::R)."]
pub type IDLE = crate::Reg<idle::IDLE_SPEC>;
#[doc = ""]
pub mod idle;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = ""]
pub mod mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](key::R), [`W`](key::W)."]
pub type KEY = crate::Reg<key::KEY_SPEC>;
#[doc = ""]
pub mod key;
#[doc = "Read-write, reset value `0`. Fields: [`R`](text::R), [`W`](text::W)."]
pub type TEXT = crate::Reg<text::TEXT_SPEC>;
#[doc = ""]
pub mod text;
#[doc = "Read-write, reset value `0`. Fields: [`R`](endian::R), [`W`](endian::W)."]
pub type ENDIAN = crate::Reg<endian::ENDIAN_SPEC>;
#[doc = ""]
pub mod endian;
