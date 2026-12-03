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
    #[doc = "0x00 - Tee mode control register"]
    #[inline(always)]
    pub const fn m_mode_ctrl(self, n: usize) -> M_MODE_CTRL {
        #[allow(clippy::no_effect)]
        [(); 1][n];
        unsafe { <M_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00 - Tee mode control register"]
    #[inline(always)]
    pub fn m_mode_ctrl_iter(self) -> crate::ArrayIter<M_MODE_CTRL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 1) }
    }
    #[doc = "0x04 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x90 - need_des"]
    #[inline(always)]
    pub const fn force_acc_hp(self) -> FORCE_ACC_HP {
        unsafe { <FORCE_ACC_HP>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0xfc - Version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Tee mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m_mode_ctrl::R), [`W`](m_mode_ctrl::W)."]
pub type M_MODE_CTRL = crate::Reg<m_mode_ctrl::M_MODE_CTRL_SPEC>;
#[doc = "Tee mode control register"]
pub mod m_mode_ctrl;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](force_acc_hp::R), [`W`](force_acc_hp::W)."]
pub type FORCE_ACC_HP = crate::Reg<force_acc_hp::FORCE_ACC_HP_SPEC>;
#[doc = "need_des"]
pub mod force_acc_hp;
#[doc = "Version register\n\nRead-write, reset value `0x0220_5270`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version register"]
pub mod date;
