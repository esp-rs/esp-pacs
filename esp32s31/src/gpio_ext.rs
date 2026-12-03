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
    #[doc = "0x00 - Clock Gating Configure Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - MISC Register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(self) -> SIGMADELTA_MISC {
        unsafe { <SIGMADELTA_MISC>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08..0x28 - Duty cycle configuration register for SDM channel %s"]
    #[inline(always)]
    pub const fn sigmadelta(self, n: usize) -> SIGMADELTA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <SIGMADELTA>::from_ptr(self.ptr.wrapping_add(8 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x08..0x28 - Duty cycle configuration register for SDM channel %s"]
    #[inline(always)]
    pub fn sigmadelta_iter(self) -> crate::ArrayIter<SIGMADELTA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(8), 4, 8) }
    }
    #[doc = "0xd8..0xf8 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub const fn glitch_filter_ch(self, n: usize) -> GLITCH_FILTER_CH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <GLITCH_FILTER_CH>::from_ptr(self.ptr.wrapping_add(216 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xd8..0xf8 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub fn glitch_filter_ch_iter(self) -> crate::ArrayIter<GLITCH_FILTER_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(216), 4, 8) }
    }
    #[doc = "0x118..0x138 - ETM configuration register for channel %s"]
    #[inline(always)]
    pub const fn etm_event_ch_cfg(self, n: usize) -> ETM_EVENT_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <ETM_EVENT_CH_CFG>::from_ptr(self.ptr.wrapping_add(280 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x118..0x138 - ETM configuration register for channel %s"]
    #[inline(always)]
    pub fn etm_event_ch_cfg_iter(self) -> crate::ArrayIter<ETM_EVENT_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(280), 4, 8) }
    }
    #[doc = "0x158 - GPIO selection register 0 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p0_cfg(self) -> ETM_TASK_P0_CFG {
        unsafe { <ETM_TASK_P0_CFG>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - GPIO selection register 1 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p1_cfg(self) -> ETM_TASK_P1_CFG {
        unsafe { <ETM_TASK_P1_CFG>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - GPIO selection register 2 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p2_cfg(self) -> ETM_TASK_P2_CFG {
        unsafe { <ETM_TASK_P2_CFG>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - GPIO selection register 3 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p3_cfg(self) -> ETM_TASK_P3_CFG {
        unsafe { <ETM_TASK_P3_CFG>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - GPIO selection register 4 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p4_cfg(self) -> ETM_TASK_P4_CFG {
        unsafe { <ETM_TASK_P4_CFG>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - GPIO selection register 5 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p5_cfg(self) -> ETM_TASK_P5_CFG {
        unsafe { <ETM_TASK_P5_CFG>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - GPIO selection register 6 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p6_cfg(self) -> ETM_TASK_P6_CFG {
        unsafe { <ETM_TASK_P6_CFG>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - GPIO selection register 7 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p7_cfg(self) -> ETM_TASK_P7_CFG {
        unsafe { <ETM_TASK_P7_CFG>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - GPIO selection register 8 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p8_cfg(self) -> ETM_TASK_P8_CFG {
        unsafe { <ETM_TASK_P8_CFG>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - GPIO selection register 9 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p9_cfg(self) -> ETM_TASK_P9_CFG {
        unsafe { <ETM_TASK_P9_CFG>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - GPIO selection register 10 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p10_cfg(self) -> ETM_TASK_P10_CFG {
        unsafe { <ETM_TASK_P10_CFG>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - GPIO selection register 11 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p11_cfg(self) -> ETM_TASK_P11_CFG {
        unsafe { <ETM_TASK_P11_CFG>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - GPIO selection register 12 for ETM"]
    #[inline(always)]
    pub const fn etm_task_p12_cfg(self) -> ETM_TASK_P12_CFG {
        unsafe { <ETM_TASK_P12_CFG>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x1fc - Version control register"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Clock Gating Configure Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock Gating Configure Register"]
pub mod clock_gate;
#[doc = "MISC Register\n\nRead-write, reset value `0`. Fields: [`R`](sigmadelta_misc::R), [`W`](sigmadelta_misc::W)."]
pub type SIGMADELTA_MISC = crate::Reg<sigmadelta_misc::SIGMADELTA_MISC_SPEC>;
#[doc = "MISC Register"]
pub mod sigmadelta_misc;
#[doc = "Duty cycle configuration register for SDM channel %s\n\nRead-write, reset value `0xff00`. Fields: [`R`](sigmadelta::R), [`W`](sigmadelta::W)."]
pub type SIGMADELTA = crate::Reg<sigmadelta::SIGMADELTA_SPEC>;
#[doc = "Duty cycle configuration register for SDM channel %s"]
pub mod sigmadelta;
#[doc = "Glitch Filter Configure Register of Channel%s\n\nRead-write, reset value `0`. Fields: [`R`](glitch_filter_ch::R), [`W`](glitch_filter_ch::W)."]
pub type GLITCH_FILTER_CH = crate::Reg<glitch_filter_ch::GLITCH_FILTER_CH_SPEC>;
#[doc = "Glitch Filter Configure Register of Channel%s"]
pub mod glitch_filter_ch;
#[doc = "ETM configuration register for channel %s\n\nRead-write, reset value `0`. Fields: [`R`](etm_event_ch_cfg::R), [`W`](etm_event_ch_cfg::W)."]
pub type ETM_EVENT_CH_CFG = crate::Reg<etm_event_ch_cfg::ETM_EVENT_CH_CFG_SPEC>;
#[doc = "ETM configuration register for channel %s"]
pub mod etm_event_ch_cfg;
#[doc = "GPIO selection register 0 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p0_cfg::R), [`W`](etm_task_p0_cfg::W)."]
pub type ETM_TASK_P0_CFG = crate::Reg<etm_task_p0_cfg::ETM_TASK_P0_CFG_SPEC>;
#[doc = "GPIO selection register 0 for ETM"]
pub mod etm_task_p0_cfg;
#[doc = "GPIO selection register 1 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p1_cfg::R), [`W`](etm_task_p1_cfg::W)."]
pub type ETM_TASK_P1_CFG = crate::Reg<etm_task_p1_cfg::ETM_TASK_P1_CFG_SPEC>;
#[doc = "GPIO selection register 1 for ETM"]
pub mod etm_task_p1_cfg;
#[doc = "GPIO selection register 2 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p2_cfg::R), [`W`](etm_task_p2_cfg::W)."]
pub type ETM_TASK_P2_CFG = crate::Reg<etm_task_p2_cfg::ETM_TASK_P2_CFG_SPEC>;
#[doc = "GPIO selection register 2 for ETM"]
pub mod etm_task_p2_cfg;
#[doc = "GPIO selection register 3 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p3_cfg::R), [`W`](etm_task_p3_cfg::W)."]
pub type ETM_TASK_P3_CFG = crate::Reg<etm_task_p3_cfg::ETM_TASK_P3_CFG_SPEC>;
#[doc = "GPIO selection register 3 for ETM"]
pub mod etm_task_p3_cfg;
#[doc = "GPIO selection register 4 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p4_cfg::R), [`W`](etm_task_p4_cfg::W)."]
pub type ETM_TASK_P4_CFG = crate::Reg<etm_task_p4_cfg::ETM_TASK_P4_CFG_SPEC>;
#[doc = "GPIO selection register 4 for ETM"]
pub mod etm_task_p4_cfg;
#[doc = "GPIO selection register 5 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p5_cfg::R), [`W`](etm_task_p5_cfg::W)."]
pub type ETM_TASK_P5_CFG = crate::Reg<etm_task_p5_cfg::ETM_TASK_P5_CFG_SPEC>;
#[doc = "GPIO selection register 5 for ETM"]
pub mod etm_task_p5_cfg;
#[doc = "GPIO selection register 6 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p6_cfg::R), [`W`](etm_task_p6_cfg::W)."]
pub type ETM_TASK_P6_CFG = crate::Reg<etm_task_p6_cfg::ETM_TASK_P6_CFG_SPEC>;
#[doc = "GPIO selection register 6 for ETM"]
pub mod etm_task_p6_cfg;
#[doc = "GPIO selection register 7 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p7_cfg::R), [`W`](etm_task_p7_cfg::W)."]
pub type ETM_TASK_P7_CFG = crate::Reg<etm_task_p7_cfg::ETM_TASK_P7_CFG_SPEC>;
#[doc = "GPIO selection register 7 for ETM"]
pub mod etm_task_p7_cfg;
#[doc = "GPIO selection register 8 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p8_cfg::R), [`W`](etm_task_p8_cfg::W)."]
pub type ETM_TASK_P8_CFG = crate::Reg<etm_task_p8_cfg::ETM_TASK_P8_CFG_SPEC>;
#[doc = "GPIO selection register 8 for ETM"]
pub mod etm_task_p8_cfg;
#[doc = "GPIO selection register 9 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p9_cfg::R), [`W`](etm_task_p9_cfg::W)."]
pub type ETM_TASK_P9_CFG = crate::Reg<etm_task_p9_cfg::ETM_TASK_P9_CFG_SPEC>;
#[doc = "GPIO selection register 9 for ETM"]
pub mod etm_task_p9_cfg;
#[doc = "GPIO selection register 10 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p10_cfg::R), [`W`](etm_task_p10_cfg::W)."]
pub type ETM_TASK_P10_CFG = crate::Reg<etm_task_p10_cfg::ETM_TASK_P10_CFG_SPEC>;
#[doc = "GPIO selection register 10 for ETM"]
pub mod etm_task_p10_cfg;
#[doc = "GPIO selection register 11 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p11_cfg::R), [`W`](etm_task_p11_cfg::W)."]
pub type ETM_TASK_P11_CFG = crate::Reg<etm_task_p11_cfg::ETM_TASK_P11_CFG_SPEC>;
#[doc = "GPIO selection register 11 for ETM"]
pub mod etm_task_p11_cfg;
#[doc = "GPIO selection register 12 for ETM\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p12_cfg::R), [`W`](etm_task_p12_cfg::W)."]
pub type ETM_TASK_P12_CFG = crate::Reg<etm_task_p12_cfg::ETM_TASK_P12_CFG_SPEC>;
#[doc = "GPIO selection register 12 for ETM"]
pub mod etm_task_p12_cfg;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_8150`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Version control register"]
pub mod version;
