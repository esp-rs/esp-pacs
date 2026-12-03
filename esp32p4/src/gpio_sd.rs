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
    #[doc = "0x00..0x20 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub const fn sigmadelta(self, n: usize) -> SIGMADELTA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <SIGMADELTA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - Duty Cycle Configure Register of SDM%s"]
    #[inline(always)]
    pub fn sigmadelta_iter(self) -> crate::ArrayIter<SIGMADELTA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20 - Clock Gating Configure Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - MISC Register"]
    #[inline(always)]
    pub const fn sigmadelta_misc(self) -> SIGMADELTA_MISC {
        unsafe { <SIGMADELTA_MISC>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x30..0x50 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub const fn glitch_filter_ch(self, n: usize) -> GLITCH_FILTER_CH {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <GLITCH_FILTER_CH>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x50 - Glitch Filter Configure Register of Channel%s"]
    #[inline(always)]
    pub fn glitch_filter_ch_iter(self) -> crate::ArrayIter<GLITCH_FILTER_CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 8) }
    }
    #[doc = "0x60..0x80 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub const fn etm_event_ch_cfg(self, n: usize) -> ETM_EVENT_CH_CFG {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <ETM_EVENT_CH_CFG>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x80 - Etm Config register of Channel%s"]
    #[inline(always)]
    pub fn etm_event_ch_cfg_iter(self) -> crate::ArrayIter<ETM_EVENT_CH_CFG> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 8) }
    }
    #[doc = "0xa0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p0_cfg(self) -> ETM_TASK_P0_CFG {
        unsafe { <ETM_TASK_P0_CFG>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p1_cfg(self) -> ETM_TASK_P1_CFG {
        unsafe { <ETM_TASK_P1_CFG>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p2_cfg(self) -> ETM_TASK_P2_CFG {
        unsafe { <ETM_TASK_P2_CFG>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p3_cfg(self) -> ETM_TASK_P3_CFG {
        unsafe { <ETM_TASK_P3_CFG>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p4_cfg(self) -> ETM_TASK_P4_CFG {
        unsafe { <ETM_TASK_P4_CFG>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p5_cfg(self) -> ETM_TASK_P5_CFG {
        unsafe { <ETM_TASK_P5_CFG>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p6_cfg(self) -> ETM_TASK_P6_CFG {
        unsafe { <ETM_TASK_P6_CFG>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p7_cfg(self) -> ETM_TASK_P7_CFG {
        unsafe { <ETM_TASK_P7_CFG>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p8_cfg(self) -> ETM_TASK_P8_CFG {
        unsafe { <ETM_TASK_P8_CFG>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p9_cfg(self) -> ETM_TASK_P9_CFG {
        unsafe { <ETM_TASK_P9_CFG>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p10_cfg(self) -> ETM_TASK_P10_CFG {
        unsafe { <ETM_TASK_P10_CFG>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p11_cfg(self) -> ETM_TASK_P11_CFG {
        unsafe { <ETM_TASK_P11_CFG>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p12_cfg(self) -> ETM_TASK_P12_CFG {
        unsafe { <ETM_TASK_P12_CFG>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Etm Configure Register to decide which GPIO been chosen"]
    #[inline(always)]
    pub const fn etm_task_p13_cfg(self) -> ETM_TASK_P13_CFG {
        unsafe { <ETM_TASK_P13_CFG>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xfc - Version Control Register"]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Duty Cycle Configure Register of SDM%s\n\nRead-write, reset value `0xff00`. Fields: [`R`](sigmadelta::R), [`W`](sigmadelta::W)."]
pub type SIGMADELTA = crate::Reg<sigmadelta::SIGMADELTA_SPEC>;
#[doc = "Duty Cycle Configure Register of SDM%s"]
pub mod sigmadelta;
#[doc = "Clock Gating Configure Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock Gating Configure Register"]
pub mod clock_gate;
#[doc = "MISC Register\n\nRead-write, reset value `0`. Fields: [`R`](sigmadelta_misc::R), [`W`](sigmadelta_misc::W)."]
pub type SIGMADELTA_MISC = crate::Reg<sigmadelta_misc::SIGMADELTA_MISC_SPEC>;
#[doc = "MISC Register"]
pub mod sigmadelta_misc;
#[doc = "Glitch Filter Configure Register of Channel%s\n\nRead-write, reset value `0`. Fields: [`R`](glitch_filter_ch::R), [`W`](glitch_filter_ch::W)."]
pub type GLITCH_FILTER_CH = crate::Reg<glitch_filter_ch::GLITCH_FILTER_CH_SPEC>;
#[doc = "Glitch Filter Configure Register of Channel%s"]
pub mod glitch_filter_ch;
#[doc = "Etm Config register of Channel%s\n\nRead-write, reset value `0`. Fields: [`R`](etm_event_ch_cfg::R), [`W`](etm_event_ch_cfg::W)."]
pub type ETM_EVENT_CH_CFG = crate::Reg<etm_event_ch_cfg::ETM_EVENT_CH_CFG_SPEC>;
#[doc = "Etm Config register of Channel%s"]
pub mod etm_event_ch_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p0_cfg::R), [`W`](etm_task_p0_cfg::W)."]
pub type ETM_TASK_P0_CFG = crate::Reg<etm_task_p0_cfg::ETM_TASK_P0_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p0_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p1_cfg::R), [`W`](etm_task_p1_cfg::W)."]
pub type ETM_TASK_P1_CFG = crate::Reg<etm_task_p1_cfg::ETM_TASK_P1_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p1_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p2_cfg::R), [`W`](etm_task_p2_cfg::W)."]
pub type ETM_TASK_P2_CFG = crate::Reg<etm_task_p2_cfg::ETM_TASK_P2_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p2_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p3_cfg::R), [`W`](etm_task_p3_cfg::W)."]
pub type ETM_TASK_P3_CFG = crate::Reg<etm_task_p3_cfg::ETM_TASK_P3_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p3_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p4_cfg::R), [`W`](etm_task_p4_cfg::W)."]
pub type ETM_TASK_P4_CFG = crate::Reg<etm_task_p4_cfg::ETM_TASK_P4_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p4_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p5_cfg::R), [`W`](etm_task_p5_cfg::W)."]
pub type ETM_TASK_P5_CFG = crate::Reg<etm_task_p5_cfg::ETM_TASK_P5_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p5_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p6_cfg::R), [`W`](etm_task_p6_cfg::W)."]
pub type ETM_TASK_P6_CFG = crate::Reg<etm_task_p6_cfg::ETM_TASK_P6_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p6_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p7_cfg::R), [`W`](etm_task_p7_cfg::W)."]
pub type ETM_TASK_P7_CFG = crate::Reg<etm_task_p7_cfg::ETM_TASK_P7_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p7_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p8_cfg::R), [`W`](etm_task_p8_cfg::W)."]
pub type ETM_TASK_P8_CFG = crate::Reg<etm_task_p8_cfg::ETM_TASK_P8_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p8_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p9_cfg::R), [`W`](etm_task_p9_cfg::W)."]
pub type ETM_TASK_P9_CFG = crate::Reg<etm_task_p9_cfg::ETM_TASK_P9_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p9_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p10_cfg::R), [`W`](etm_task_p10_cfg::W)."]
pub type ETM_TASK_P10_CFG = crate::Reg<etm_task_p10_cfg::ETM_TASK_P10_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p10_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p11_cfg::R), [`W`](etm_task_p11_cfg::W)."]
pub type ETM_TASK_P11_CFG = crate::Reg<etm_task_p11_cfg::ETM_TASK_P11_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p11_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p12_cfg::R), [`W`](etm_task_p12_cfg::W)."]
pub type ETM_TASK_P12_CFG = crate::Reg<etm_task_p12_cfg::ETM_TASK_P12_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p12_cfg;
#[doc = "Etm Configure Register to decide which GPIO been chosen\n\nRead-write, reset value `0`. Fields: [`R`](etm_task_p13_cfg::R), [`W`](etm_task_p13_cfg::W)."]
pub type ETM_TASK_P13_CFG = crate::Reg<etm_task_p13_cfg::ETM_TASK_P13_CFG_SPEC>;
#[doc = "Etm Configure Register to decide which GPIO been chosen"]
pub mod etm_task_p13_cfg;
#[doc = "Version Control Register\n\nRead-write, reset value `0x0220_3050`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Version Control Register"]
pub mod version;
