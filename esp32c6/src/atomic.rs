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
    #[doc = "0x00 - hardware lock regsiter"]
    #[inline(always)]
    pub const fn addr_lock(self) -> ADDR_LOCK {
        unsafe { <ADDR_LOCK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - gloable lr address regsiter"]
    #[inline(always)]
    pub const fn lr_addr(self) -> LR_ADDR {
        unsafe { <LR_ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - gloable lr value regsiter"]
    #[inline(always)]
    pub const fn lr_value(self) -> LR_VALUE {
        unsafe { <LR_VALUE>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - lock status regsiter"]
    #[inline(always)]
    pub const fn lock_status(self) -> LOCK_STATUS {
        unsafe { <LOCK_STATUS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - wait counter register"]
    #[inline(always)]
    pub const fn counter(self) -> COUNTER {
        unsafe { <COUNTER>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
}
#[doc = "hardware lock regsiter\n\nRead-write, reset value `0`. Fields: [`R`](addr_lock::R), [`W`](addr_lock::W)."]
pub type ADDR_LOCK = crate::Reg<addr_lock::ADDR_LOCK_SPEC>;
#[doc = "hardware lock regsiter"]
pub mod addr_lock;
#[doc = "gloable lr address regsiter\n\nRead-write, reset value `0`. Fields: [`R`](lr_addr::R), [`W`](lr_addr::W)."]
pub type LR_ADDR = crate::Reg<lr_addr::LR_ADDR_SPEC>;
#[doc = "gloable lr address regsiter"]
pub mod lr_addr;
#[doc = "gloable lr value regsiter\n\nRead-write, reset value `0`. Fields: [`R`](lr_value::R), [`W`](lr_value::W)."]
pub type LR_VALUE = crate::Reg<lr_value::LR_VALUE_SPEC>;
#[doc = "gloable lr value regsiter"]
pub mod lr_value;
#[doc = "lock status regsiter\n\nRead-only, reset value `0`. Fields: [`R`](lock_status::R)."]
pub type LOCK_STATUS = crate::Reg<lock_status::LOCK_STATUS_SPEC>;
#[doc = "lock status regsiter"]
pub mod lock_status;
#[doc = "wait counter register\n\nRead-write, reset value `0`. Fields: [`R`](counter::R), [`W`](counter::W)."]
pub type COUNTER = crate::Reg<counter::COUNTER_SPEC>;
#[doc = "wait counter register"]
pub mod counter;
