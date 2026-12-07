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
    #[doc = "0x00 - LEDC_LSTIMER0_CONF."]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - LEDC_LSTIMER0_VALUE."]
    #[inline(always)]
    pub const fn value(self) -> VALUE {
        unsafe { <VALUE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "LEDC_LSTIMER0_CONF.\n\nRead-write, reset value `0x0080_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "LEDC_LSTIMER0_CONF."]
pub mod conf;
#[doc = "LEDC_LSTIMER0_VALUE.\n\nRead-only, reset value `0`. Fields: [`R`](value::R)."]
pub type VALUE = crate::Reg<value::VALUE_SPEC>;
#[doc = "LEDC_LSTIMER0_VALUE."]
pub mod value;
