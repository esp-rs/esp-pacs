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
    #[doc = "0x18 - Configures the sleep / reject / wakeup state"]
    #[inline(always)]
    pub const fn state0(self) -> STATE0 {
        unsafe { <STATE0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0xf8 - Configure coprocessor timer"]
    #[inline(always)]
    pub const fn ulp_cp_timer(self) -> ULP_CP_TIMER {
        unsafe { <ULP_CP_TIMER>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - ULP-FSM configuration register"]
    #[inline(always)]
    pub const fn ulp_cp_ctrl(self) -> ULP_CP_CTRL {
        unsafe { <ULP_CP_CTRL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - ULP-RISCV configuration register"]
    #[inline(always)]
    pub const fn cocpu_ctrl(self) -> COCPU_CTRL {
        unsafe { <COCPU_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x130 - Configure sleep cycle of the timer"]
    #[inline(always)]
    pub const fn ulp_cp_timer_1(self) -> ULP_CP_TIMER_1 {
        unsafe { <ULP_CP_TIMER_1>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
}
#[doc = "Configures the sleep / reject / wakeup state\n\nRead-write, reset value `0`. Fields: [`R`](state0::R), [`W`](state0::W)."]
pub type STATE0 = crate::Reg<state0::STATE0_SPEC>;
#[doc = "Configures the sleep / reject / wakeup state"]
pub mod state0;
#[doc = "Configure coprocessor timer\n\nRead-write, reset value `0`. Fields: [`R`](ulp_cp_timer::R), [`W`](ulp_cp_timer::W)."]
pub type ULP_CP_TIMER = crate::Reg<ulp_cp_timer::ULP_CP_TIMER_SPEC>;
#[doc = "Configure coprocessor timer"]
pub mod ulp_cp_timer;
#[doc = "ULP-FSM configuration register\n\nRead-write, reset value `0x0010_0200`. Fields: [`R`](ulp_cp_ctrl::R), [`W`](ulp_cp_ctrl::W)."]
pub type ULP_CP_CTRL = crate::Reg<ulp_cp_ctrl::ULP_CP_CTRL_SPEC>;
#[doc = "ULP-FSM configuration register"]
pub mod ulp_cp_ctrl;
#[doc = "ULP-RISCV configuration register\n\nRead-write, reset value `0x008a_0810`. Fields: [`R`](cocpu_ctrl::R), [`W`](cocpu_ctrl::W)."]
pub type COCPU_CTRL = crate::Reg<cocpu_ctrl::COCPU_CTRL_SPEC>;
#[doc = "ULP-RISCV configuration register"]
pub mod cocpu_ctrl;
#[doc = "Configure sleep cycle of the timer\n\nRead-write, reset value `0xc800`. Fields: [`R`](ulp_cp_timer_1::R), [`W`](ulp_cp_timer_1::W)."]
pub type ULP_CP_TIMER_1 = crate::Reg<ulp_cp_timer_1::ULP_CP_TIMER_1_SPEC>;
#[doc = "Configure sleep cycle of the timer"]
pub mod ulp_cp_timer_1;
