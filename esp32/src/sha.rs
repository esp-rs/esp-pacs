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
    #[doc = "0x00..0x80 - "]
    #[inline(always)]
    pub const fn text(self, n: usize) -> TEXT {
        #[allow(clippy::no_effect)]
        [(); 32][n];
        unsafe { <TEXT>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x80 - "]
    #[inline(always)]
    pub fn text_iter(self) -> crate::ArrayIter<TEXT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 32) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn sha1_start(self) -> SHA1_START {
        unsafe { <SHA1_START>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn sha1_continue(self) -> SHA1_CONTINUE {
        unsafe { <SHA1_CONTINUE>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn sha1_load(self) -> SHA1_LOAD {
        unsafe { <SHA1_LOAD>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn sha1_busy(self) -> SHA1_BUSY {
        unsafe { <SHA1_BUSY>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn sha256_start(self) -> SHA256_START {
        unsafe { <SHA256_START>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn sha256_continue(self) -> SHA256_CONTINUE {
        unsafe { <SHA256_CONTINUE>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn sha256_load(self) -> SHA256_LOAD {
        unsafe { <SHA256_LOAD>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn sha256_busy(self) -> SHA256_BUSY {
        unsafe { <SHA256_BUSY>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn sha384_start(self) -> SHA384_START {
        unsafe { <SHA384_START>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn sha384_continue(self) -> SHA384_CONTINUE {
        unsafe { <SHA384_CONTINUE>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn sha384_load(self) -> SHA384_LOAD {
        unsafe { <SHA384_LOAD>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn sha384_busy(self) -> SHA384_BUSY {
        unsafe { <SHA384_BUSY>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn sha512_start(self) -> SHA512_START {
        unsafe { <SHA512_START>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn sha512_continue(self) -> SHA512_CONTINUE {
        unsafe { <SHA512_CONTINUE>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn sha512_load(self) -> SHA512_LOAD {
        unsafe { <SHA512_LOAD>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn sha512_busy(self) -> SHA512_BUSY {
        unsafe { <SHA512_BUSY>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](text::R), [`W`](text::W)."]
pub type TEXT = crate::Reg<text::TEXT_SPEC>;
#[doc = ""]
pub mod text;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha1_start::W)."]
pub type SHA1_START = crate::Reg<sha1_start::SHA1_START_SPEC>;
#[doc = ""]
pub mod sha1_start;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha1_continue::W)."]
pub type SHA1_CONTINUE = crate::Reg<sha1_continue::SHA1_CONTINUE_SPEC>;
#[doc = ""]
pub mod sha1_continue;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha1_load::W)."]
pub type SHA1_LOAD = crate::Reg<sha1_load::SHA1_LOAD_SPEC>;
#[doc = ""]
pub mod sha1_load;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sha1_busy::R)."]
pub type SHA1_BUSY = crate::Reg<sha1_busy::SHA1_BUSY_SPEC>;
#[doc = ""]
pub mod sha1_busy;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha256_start::W)."]
pub type SHA256_START = crate::Reg<sha256_start::SHA256_START_SPEC>;
#[doc = ""]
pub mod sha256_start;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha256_continue::W)."]
pub type SHA256_CONTINUE = crate::Reg<sha256_continue::SHA256_CONTINUE_SPEC>;
#[doc = ""]
pub mod sha256_continue;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha256_load::W)."]
pub type SHA256_LOAD = crate::Reg<sha256_load::SHA256_LOAD_SPEC>;
#[doc = ""]
pub mod sha256_load;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sha256_busy::R)."]
pub type SHA256_BUSY = crate::Reg<sha256_busy::SHA256_BUSY_SPEC>;
#[doc = ""]
pub mod sha256_busy;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha384_start::W)."]
pub type SHA384_START = crate::Reg<sha384_start::SHA384_START_SPEC>;
#[doc = ""]
pub mod sha384_start;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha384_continue::W)."]
pub type SHA384_CONTINUE = crate::Reg<sha384_continue::SHA384_CONTINUE_SPEC>;
#[doc = ""]
pub mod sha384_continue;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha384_load::W)."]
pub type SHA384_LOAD = crate::Reg<sha384_load::SHA384_LOAD_SPEC>;
#[doc = ""]
pub mod sha384_load;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sha384_busy::R)."]
pub type SHA384_BUSY = crate::Reg<sha384_busy::SHA384_BUSY_SPEC>;
#[doc = ""]
pub mod sha384_busy;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha512_start::W)."]
pub type SHA512_START = crate::Reg<sha512_start::SHA512_START_SPEC>;
#[doc = ""]
pub mod sha512_start;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha512_continue::W)."]
pub type SHA512_CONTINUE = crate::Reg<sha512_continue::SHA512_CONTINUE_SPEC>;
#[doc = ""]
pub mod sha512_continue;
#[doc = "Write-only, reset value `0`. Fields: [`W`](sha512_load::W)."]
pub type SHA512_LOAD = crate::Reg<sha512_load::SHA512_LOAD_SPEC>;
#[doc = ""]
pub mod sha512_load;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sha512_busy::R)."]
pub type SHA512_BUSY = crate::Reg<sha512_busy::SHA512_BUSY_SPEC>;
#[doc = ""]
pub mod sha512_busy;
