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
    #[doc = "0x18 - configure chip sleep"]
    #[inline(always)]
    pub const fn rtc_state0(self) -> RTC_STATE0 {
        unsafe { <RTC_STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0xfc - configure ulp"]
    #[inline(always)]
    pub const fn rtc_ulp_cp_timer(self) -> RTC_ULP_CP_TIMER {
        unsafe { <RTC_ULP_CP_TIMER>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - configure ulp"]
    #[inline(always)]
    pub const fn rtc_ulp_cp_ctrl(self) -> RTC_ULP_CP_CTRL {
        unsafe { <RTC_ULP_CP_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - configure ulp-riscv"]
    #[inline(always)]
    pub const fn cocpu_ctrl(self) -> COCPU_CTRL {
        unsafe { <COCPU_CTRL>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x134 - configure ulp sleep time"]
    #[inline(always)]
    pub const fn rtc_ulp_cp_timer_1(self) -> RTC_ULP_CP_TIMER_1 {
        unsafe { <RTC_ULP_CP_TIMER_1>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
}
#[doc = "configure chip sleep\n\nRead-write, reset value `0`. Fields: [`R`](rtc_state0::R), [`W`](rtc_state0::W)."]
pub type RTC_STATE0 = crate::Reg<rtc_state0::RTC_STATE0_SPEC>;
#[doc = "configure chip sleep"]
pub mod rtc_state0;
#[doc = "configure ulp\n\nRead-write, reset value `0`. Fields: [`R`](rtc_ulp_cp_timer::R), [`W`](rtc_ulp_cp_timer::W)."]
pub type RTC_ULP_CP_TIMER = crate::Reg<rtc_ulp_cp_timer::RTC_ULP_CP_TIMER_SPEC>;
#[doc = "configure ulp"]
pub mod rtc_ulp_cp_timer;
#[doc = "configure ulp\n\nRead-write, reset value `0x0010_0200`. Fields: [`R`](rtc_ulp_cp_ctrl::R), [`W`](rtc_ulp_cp_ctrl::W)."]
pub type RTC_ULP_CP_CTRL = crate::Reg<rtc_ulp_cp_ctrl::RTC_ULP_CP_CTRL_SPEC>;
#[doc = "configure ulp"]
pub mod rtc_ulp_cp_ctrl;
#[doc = "configure ulp-riscv\n\nRead-write, reset value `0x008a_0810`. Fields: [`R`](cocpu_ctrl::R), [`W`](cocpu_ctrl::W)."]
pub type COCPU_CTRL = crate::Reg<cocpu_ctrl::COCPU_CTRL_SPEC>;
#[doc = "configure ulp-riscv"]
pub mod cocpu_ctrl;
#[doc = "configure ulp sleep time\n\nRead-write, reset value `0xc800`. Fields: [`R`](rtc_ulp_cp_timer_1::R), [`W`](rtc_ulp_cp_timer_1::W)."]
pub type RTC_ULP_CP_TIMER_1 = crate::Reg<rtc_ulp_cp_timer_1::RTC_ULP_CP_TIMER_1_SPEC>;
#[doc = "configure ulp sleep time"]
pub mod rtc_ulp_cp_timer_1;
