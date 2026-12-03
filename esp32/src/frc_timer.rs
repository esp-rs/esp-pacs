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
    pub const fn timer_load(self) -> TIMER_LOAD {
        unsafe { <TIMER_LOAD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn timer_count(self) -> TIMER_COUNT {
        unsafe { <TIMER_COUNT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn timer_ctrl(self) -> TIMER_CTRL {
        unsafe { <TIMER_CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn timer_int(self) -> TIMER_INT {
        unsafe { <TIMER_INT>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn timer_alarm(self) -> TIMER_ALARM {
        unsafe { <TIMER_ALARM>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](timer_load::R), [`W`](timer_load::W)."]
pub type TIMER_LOAD = crate::Reg<timer_load::TIMER_LOAD_SPEC>;
#[doc = ""]
pub mod timer_load;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timer_count::R), [`W`](timer_count::W)."]
pub type TIMER_COUNT = crate::Reg<timer_count::TIMER_COUNT_SPEC>;
#[doc = ""]
pub mod timer_count;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timer_ctrl::R), [`W`](timer_ctrl::W)."]
pub type TIMER_CTRL = crate::Reg<timer_ctrl::TIMER_CTRL_SPEC>;
#[doc = ""]
pub mod timer_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timer_int::R), [`W`](timer_int::W)."]
pub type TIMER_INT = crate::Reg<timer_int::TIMER_INT_SPEC>;
#[doc = ""]
pub mod timer_int;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timer_alarm::R), [`W`](timer_alarm::W)."]
pub type TIMER_ALARM = crate::Reg<timer_alarm::TIMER_ALARM_SPEC>;
#[doc = ""]
pub mod timer_alarm;
