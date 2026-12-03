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
    #[doc = "0x1800 - Core-local machine software interrupt pending register"]
    #[inline(always)]
    pub const fn msip(self) -> MSIP {
        unsafe { <MSIP>::from_ptr(self.ptr.wrapping_add(6144).cast()) }
    }
    #[doc = "0x1804 - Core-local machine timer interrupt control/status register"]
    #[inline(always)]
    pub const fn mtimectl(self) -> MTIMECTL {
        unsafe { <MTIMECTL>::from_ptr(self.ptr.wrapping_add(6148).cast()) }
    }
    #[doc = "0x1808..0x1810 - Core-local system counter value"]
    #[inline(always)]
    pub const fn mtime(self) -> MTIME {
        unsafe { <MTIME>::from_ptr(self.ptr.wrapping_add(6152).cast()) }
    }
    #[doc = "0x1810..0x1818 - Core-local machine timer compare value"]
    #[inline(always)]
    pub const fn mtimecmp(self) -> MTIMECMP {
        unsafe { <MTIMECMP>::from_ptr(self.ptr.wrapping_add(6160).cast()) }
    }
    #[doc = "0x1c00 - Core-local user software interrupt pending register"]
    #[inline(always)]
    pub const fn usip(self) -> USIP {
        unsafe { <USIP>::from_ptr(self.ptr.wrapping_add(7168).cast()) }
    }
    #[doc = "0x1c04 - Core-local user timer interrupt control/status register"]
    #[inline(always)]
    pub const fn utimectl(self) -> UTIMECTL {
        unsafe { <UTIMECTL>::from_ptr(self.ptr.wrapping_add(7172).cast()) }
    }
    #[doc = "0x1c08..0x1c10 - Read-only 64-bit core local timer counter value"]
    #[inline(always)]
    pub const fn utime(self) -> UTIME {
        unsafe { <UTIME>::from_ptr(self.ptr.wrapping_add(7176).cast()) }
    }
    #[doc = "0x1c10..0x1c18 - Core-local user timer compare value"]
    #[inline(always)]
    pub const fn utimecmp(self) -> UTIMECMP {
        unsafe { <UTIMECMP>::from_ptr(self.ptr.wrapping_add(7184).cast()) }
    }
}
#[doc = "Core-local machine software interrupt pending register\n\nRead-write, reset value `0`. Fields: [`R`](msip::R), [`W`](msip::W)."]
pub type MSIP = crate::Reg<msip::MSIP_SPEC>;
#[doc = "Core-local machine software interrupt pending register"]
pub mod msip;
#[doc = "Core-local machine timer interrupt control/status register\n\nRead-write, reset value `0`. Fields: [`R`](mtimectl::R), [`W`](mtimectl::W)."]
pub type MTIMECTL = crate::Reg<mtimectl::MTIMECTL_SPEC>;
#[doc = "Core-local machine timer interrupt control/status register"]
pub mod mtimectl;
#[doc = "Core-local system counter value\n\nRead-write, reset value `0`. Fields: [`R`](mtime::R), [`W`](mtime::W)."]
pub type MTIME = crate::Reg<mtime::MTIME_SPEC>;
#[doc = "Core-local system counter value"]
pub mod mtime;
#[doc = "Core-local machine timer compare value\n\nRead-write, reset value `0`. Fields: [`R`](mtimecmp::R), [`W`](mtimecmp::W)."]
pub type MTIMECMP = crate::Reg<mtimecmp::MTIMECMP_SPEC>;
#[doc = "Core-local machine timer compare value"]
pub mod mtimecmp;
#[doc = "Core-local user software interrupt pending register\n\nRead-write, reset value `0`. Fields: [`R`](usip::R), [`W`](usip::W)."]
pub type USIP = crate::Reg<usip::USIP_SPEC>;
#[doc = "Core-local user software interrupt pending register"]
pub mod usip;
#[doc = "Core-local user timer interrupt control/status register\n\nRead-write, reset value `0`. Fields: [`R`](utimectl::R), [`W`](utimectl::W)."]
pub type UTIMECTL = crate::Reg<utimectl::UTIMECTL_SPEC>;
#[doc = "Core-local user timer interrupt control/status register"]
pub mod utimectl;
#[doc = "Read-only 64-bit core local timer counter value\n\nRead-only, reset value `0`. Fields: [`R`](utime::R)."]
pub type UTIME = crate::Reg<utime::UTIME_SPEC>;
#[doc = "Read-only 64-bit core local timer counter value"]
pub mod utime;
#[doc = "Core-local user timer compare value\n\nRead-write, reset value `0`. Fields: [`R`](utimecmp::R), [`W`](utimecmp::W)."]
pub type UTIMECMP = crate::Reg<utimecmp::UTIMECMP_SPEC>;
#[doc = "Core-local user timer compare value"]
pub mod utimecmp;
