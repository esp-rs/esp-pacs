#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster HSTIMER%s, containing HSTIMER?_CONF, HSTIMER?_VALUE"]
pub struct HSTIMER {
    ptr: *mut u8,
}
unsafe impl Send for HSTIMER {}
unsafe impl crate::FromPtr for HSTIMER {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl HSTIMER {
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
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn value(self) -> VALUE {
        unsafe { <VALUE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "Read-write, reset value `0x0100_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = ""]
pub mod conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](value::R)."]
pub type VALUE = crate::Reg<value::VALUE_SPEC>;
#[doc = ""]
pub mod value;
