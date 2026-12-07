#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster TIME%s, containing TIME?_THRESHOLD, TIME?_VALUE"]
pub struct TIME {
    ptr: *mut u8,
}
unsafe impl Send for TIME {}
unsafe impl crate::FromPtr for TIME {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl TIME {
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
    #[doc = "0x00 - TIME0_THRESHOLD"]
    #[inline(always)]
    pub const fn threshold(self) -> THRESHOLD {
        unsafe { <THRESHOLD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TIME0_VALUE"]
    #[inline(always)]
    pub const fn value(self) -> VALUE {
        unsafe { <VALUE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
}
#[doc = "TIME0_THRESHOLD\n\nRead-write, reset value `0`. Fields: [`R`](threshold::R), [`W`](threshold::W)."]
pub type THRESHOLD = crate::Reg<threshold::THRESHOLD_SPEC>;
#[doc = "TIME0_THRESHOLD"]
pub mod threshold;
#[doc = "TIME0_VALUE\n\nRead-write, reset value `0`. Fields: [`R`](value::R), [`W`](value::W)."]
pub type VALUE = crate::Reg<value::VALUE_SPEC>;
#[doc = "TIME0_VALUE"]
pub mod value;
