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
    #[doc = "0x00 - TEE mode control register"]
    #[inline(always)]
    pub const fn m0_mode_ctrl(self) -> M0_MODE_CTRL {
        unsafe { <M0_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TEE mode control register"]
    #[inline(always)]
    pub const fn m1_mode_ctrl(self) -> M1_MODE_CTRL {
        unsafe { <M1_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x0c..0x40 - TEE mode control register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `M3_MODE_CTRL` register.</div>"]
    #[inline(always)]
    pub const fn m_mode_ctrl(self, n: usize) -> M_MODE_CTRL {
        #[allow(clippy::no_effect)]
        [(); 13][n];
        unsafe { <M_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(12 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x0c..0x40 - TEE mode control register"]
    #[inline(always)]
    pub fn m_mode_ctrl_iter(self) -> crate::ArrayIter<M_MODE_CTRL> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(12), 4, 13) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m20_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m21_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m22_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m23_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m24_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m25_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m26_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m27_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m28_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m29_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m30_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m31_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m32_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m33_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m34_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m35_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m36_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m37_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m38_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m39_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m40_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m41_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m42_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m43_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m44_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m45_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m46_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m47_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m48_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m49_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m50_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m51_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m52_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m53_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m54_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m55_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m56_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m57_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m58_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m59_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m60_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m61_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m62_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m63_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m64_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m65_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m66_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m67_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m68_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m69_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m70_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m71_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m72_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m73_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m74_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m75_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m76_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m77_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m78_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m79_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m80_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m81_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m82_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m83_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m84_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m85_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m86_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x50 - TEE mode control register"]
    #[inline(always)]
    pub const fn m87_mode_ctrl(self) -> M20_MODE_CTRL {
        unsafe { <M20_MODE_CTRL>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x200 - TEE mode control register"]
    #[inline(always)]
    pub const fn supervisor_priv_sel(self) -> SUPERVISOR_PRIV_SEL {
        unsafe { <SUPERVISOR_PRIV_SEL>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x3f8 - Clock gating register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "TEE mode control register\n\nRead-write, reset value `0`. Fields: [`R`](m0_mode_ctrl::R), [`W`](m0_mode_ctrl::W)."]
pub type M0_MODE_CTRL = crate::Reg<m0_mode_ctrl::M0_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m0_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m1_mode_ctrl::R), [`W`](m1_mode_ctrl::W)."]
pub type M1_MODE_CTRL = crate::Reg<m1_mode_ctrl::M1_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m1_mode_ctrl;
#[doc = "TEE mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](m_mode_ctrl::R), [`W`](m_mode_ctrl::W)."]
pub type M_MODE_CTRL = crate::Reg<m_mode_ctrl::M_MODE_CTRL_SPEC>;
#[doc = "TEE mode control register"]
pub mod m_mode_ctrl;
pub use m_mode_ctrl as m20_mode_ctrl;
pub use M_MODE_CTRL as M20_MODE_CTRL;
#[doc = "TEE mode control register\n\nRead-write, reset value `0`. Fields: [`R`](supervisor_priv_sel::R), [`W`](supervisor_priv_sel::W)."]
pub type SUPERVISOR_PRIV_SEL = crate::Reg<supervisor_priv_sel::SUPERVISOR_PRIV_SEL_SPEC>;
#[doc = "TEE mode control register"]
pub mod supervisor_priv_sel;
#[doc = "Clock gating register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gating register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_6250`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
