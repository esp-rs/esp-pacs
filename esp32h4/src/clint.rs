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
    #[doc = "0x00 - Core-local machine software interrupt pending register"]
    #[inline(always)]
    pub const fn msip(self) -> MSIP {
        unsafe { <MSIP>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x4000..0x4008 - Core-local machine timer compare value"]
    #[inline(always)]
    pub const fn mtimecmp(self) -> MTIMECMP {
        unsafe { <MTIMECMP>::from_ptr(self.ptr.wrapping_add(16384).cast()) }
    }
    #[doc = "0x4008..0x4010 - Core-local machine timer load value"]
    #[inline(always)]
    pub const fn mtimeload(self) -> MTIMELOAD {
        unsafe { <MTIMELOAD>::from_ptr(self.ptr.wrapping_add(16392).cast()) }
    }
    #[doc = "0x4010 - Core-local machine timer interrupt control/status register"]
    #[inline(always)]
    pub const fn mtimectl(self) -> MTIMECTL {
        unsafe { <MTIMECTL>::from_ptr(self.ptr.wrapping_add(16400).cast()) }
    }
    #[doc = "0xbff8..0xc000 - Core-local system counter value"]
    #[inline(always)]
    pub const fn mtime(self) -> MTIME {
        unsafe { <MTIME>::from_ptr(self.ptr.wrapping_add(49144).cast()) }
    }
}
#[doc = "Core-local machine software interrupt pending register\n\nRead-write, reset value `0`. Fields: [`R`](msip::R), [`W`](msip::W)."]
pub type MSIP = crate::Reg<msip::MSIP_SPEC>;
#[doc = "Core-local machine software interrupt pending register"]
pub mod msip;
#[doc = "Core-local machine timer compare value\n\nRead-write, reset value `0`. Fields: [`R`](mtimecmp::R), [`W`](mtimecmp::W)."]
pub type MTIMECMP = crate::Reg<mtimecmp::MTIMECMP_SPEC>;
#[doc = "Core-local machine timer compare value"]
pub mod mtimecmp;
#[doc = "Core-local machine timer load value\n\nRead-write, reset value `0`. Fields: [`R`](mtimeload::R), [`W`](mtimeload::W)."]
pub type MTIMELOAD = crate::Reg<mtimeload::MTIMELOAD_SPEC>;
#[doc = "Core-local machine timer load value"]
pub mod mtimeload;
#[doc = "Core-local machine timer interrupt control/status register\n\nRead-write, reset value `0x01`. Fields: [`R`](mtimectl::R), [`W`](mtimectl::W)."]
pub type MTIMECTL = crate::Reg<mtimectl::MTIMECTL_SPEC>;
#[doc = "Core-local machine timer interrupt control/status register"]
pub mod mtimectl;
#[doc = "Core-local system counter value\n\nRead-only, reset value `0`. Fields: [`R`](mtime::R)."]
pub type MTIME = crate::Reg<mtime::MTIME_SPEC>;
#[doc = "Core-local system counter value"]
pub mod mtime;
