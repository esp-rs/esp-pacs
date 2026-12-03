#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster TIMER%s, containing TIMER?_CONF, TIMER?_VALUE"]
pub struct TIMER {
    ptr: *mut u8,
}
unsafe impl Send for TIMER {}
unsafe impl crate::FromPtr for TIMER {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TIMER {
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
    #[doc = "0x00 - Timer 0 configuration register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Timer 0 current counter value register"]
    #[inline(always)]
    pub const fn value(self) -> VALUE {
        unsafe { <VALUE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Timer 0 configuration register\n\nRead-write, reset value `0x0100_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "Timer 0 configuration register"]
pub mod conf;
#[doc = "Timer 0 current counter value register\n\nRead-only, reset value `0`. Fields: [`R`](value::R)."]
pub type VALUE = crate::Reg<value::VALUE_SPEC>;
#[doc = "Timer 0 current counter value register"]
pub mod value;
