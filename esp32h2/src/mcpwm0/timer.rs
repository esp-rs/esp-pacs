#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster TIMER%s, containing TIMER?_CFG0, TIMER?_CFG1, TIMER?_SYNC, TIMER?_STATUS"]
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
    #[doc = "0x00 - PWM TIMERx period and update method configuration register."]
    #[inline(always)]
    pub const fn cfg0(self) -> CFG0 {
        unsafe { <CFG0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - PWM TIMERx working mode and start/stop control configuration register."]
    #[inline(always)]
    pub const fn cfg1(self) -> CFG1 {
        unsafe { <CFG1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - PWM TIMERx sync function configuration register."]
    #[inline(always)]
    pub const fn sync(self) -> SYNC {
        unsafe { <SYNC>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - PWM TIMERx status register."]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
}
#[doc = "PWM TIMERx period and update method configuration register.\n\nRead-write, reset value `0xff00`. Fields: [`R`](cfg0::R), [`W`](cfg0::W)."]
pub type CFG0 = crate::Reg<cfg0::CFG0_SPEC>;
#[doc = "PWM TIMERx period and update method configuration register."]
pub mod cfg0;
#[doc = "PWM TIMERx working mode and start/stop control configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](cfg1::R), [`W`](cfg1::W)."]
pub type CFG1 = crate::Reg<cfg1::CFG1_SPEC>;
#[doc = "PWM TIMERx working mode and start/stop control configuration register."]
pub mod cfg1;
#[doc = "PWM TIMERx sync function configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](sync::R), [`W`](sync::W)."]
pub type SYNC = crate::Reg<sync::SYNC_SPEC>;
#[doc = "PWM TIMERx sync function configuration register."]
pub mod sync;
#[doc = "PWM TIMERx status register.\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "PWM TIMERx status register."]
pub mod status;
