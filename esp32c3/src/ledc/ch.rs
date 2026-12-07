#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing CH?_CONF0, CH?_HPOINT, CH?_DUTY, CH?_CONF1, CH?_DUTY_R"]
pub struct CH {
    ptr: *mut u8,
}
unsafe impl Send for CH {}
unsafe impl crate::FromPtr for CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CH {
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
    #[doc = "0x00 - LEDC_LSCH0_CONF0."]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - LEDC_LSCH0_HPOINT."]
    #[inline(always)]
    pub const fn hpoint(self) -> HPOINT {
        unsafe { <HPOINT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - LEDC_LSCH0_DUTY."]
    #[inline(always)]
    pub const fn duty(self) -> DUTY {
        unsafe { <DUTY>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - LEDC_LSCH0_CONF1."]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - LEDC_LSCH0_DUTY_R."]
    #[inline(always)]
    pub const fn duty_r(self) -> DUTY_R {
        unsafe { <DUTY_R>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
}
#[doc = "LEDC_LSCH0_CONF0.\n\nRead-write, reset value `0`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "LEDC_LSCH0_CONF0."]
pub mod conf0;
#[doc = "LEDC_LSCH0_HPOINT.\n\nRead-write, reset value `0`. Fields: [`R`](hpoint::R), [`W`](hpoint::W)."]
pub type HPOINT = crate::Reg<hpoint::HPOINT_SPEC>;
#[doc = "LEDC_LSCH0_HPOINT."]
pub mod hpoint;
#[doc = "LEDC_LSCH0_DUTY.\n\nRead-write, reset value `0`. Fields: [`R`](duty::R), [`W`](duty::W)."]
pub type DUTY = crate::Reg<duty::DUTY_SPEC>;
#[doc = "LEDC_LSCH0_DUTY."]
pub mod duty;
#[doc = "LEDC_LSCH0_CONF1.\n\nRead-write, reset value `0x4000_0000`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "LEDC_LSCH0_CONF1."]
pub mod conf1;
#[doc = "LEDC_LSCH0_DUTY_R.\n\nRead-only, reset value `0`. Fields: [`R`](duty_r::R)."]
pub type DUTY_R = crate::Reg<duty_r::DUTY_R_SPEC>;
#[doc = "LEDC_LSCH0_DUTY_R."]
pub mod duty_r;
