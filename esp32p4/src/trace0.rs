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
    #[doc = "0x00 - mem start addr"]
    #[inline(always)]
    pub const fn mem_start_addr(self) -> MEM_START_ADDR {
        unsafe { <MEM_START_ADDR>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - mem end addr"]
    #[inline(always)]
    pub const fn mem_end_addr(self) -> MEM_END_ADDR {
        unsafe { <MEM_END_ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - mem current addr"]
    #[inline(always)]
    pub const fn mem_current_addr(self) -> MEM_CURRENT_ADDR {
        unsafe { <MEM_CURRENT_ADDR>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - mem addr update"]
    #[inline(always)]
    pub const fn mem_addr_update(self) -> MEM_ADDR_UPDATE {
        unsafe { <MEM_ADDR_UPDATE>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - fifo status register"]
    #[inline(always)]
    pub const fn fifo_status(self) -> FIFO_STATUS {
        unsafe { <FIFO_STATUS>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - interrupt enable register"]
    #[inline(always)]
    pub const fn intr_ena(self) -> INTR_ENA {
        unsafe { <INTR_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - interrupt status register"]
    #[inline(always)]
    pub const fn intr_raw(self) -> INTR_RAW {
        unsafe { <INTR_RAW>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - interrupt clear register"]
    #[inline(always)]
    pub const fn intr_clr(self) -> INTR_CLR {
        unsafe { <INTR_CLR>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - trigger register"]
    #[inline(always)]
    pub const fn trigger(self) -> TRIGGER {
        unsafe { <TRIGGER>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - trace configuration register"]
    #[inline(always)]
    pub const fn config(self) -> CONFIG {
        unsafe { <CONFIG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - filter control register"]
    #[inline(always)]
    pub const fn filter_control(self) -> FILTER_CONTROL {
        unsafe { <FILTER_CONTROL>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - filter match control register"]
    #[inline(always)]
    pub const fn filter_match_control(self) -> FILTER_MATCH_CONTROL {
        unsafe { <FILTER_MATCH_CONTROL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - filter comparator match control register"]
    #[inline(always)]
    pub const fn filter_comparator_control(self) -> FILTER_COMPARATOR_CONTROL {
        unsafe { <FILTER_COMPARATOR_CONTROL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - primary comparator match value"]
    #[inline(always)]
    pub const fn filter_p_comparator_match(self) -> FILTER_P_COMPARATOR_MATCH {
        unsafe { <FILTER_P_COMPARATOR_MATCH>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - secondary comparator match value"]
    #[inline(always)]
    pub const fn filter_s_comparator_match(self) -> FILTER_S_COMPARATOR_MATCH {
        unsafe { <FILTER_S_COMPARATOR_MATCH>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - resync configuration register"]
    #[inline(always)]
    pub const fn resync_prolonged(self) -> RESYNC_PROLONGED {
        unsafe { <RESYNC_PROLONGED>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - AHB config register"]
    #[inline(always)]
    pub const fn ahb_config(self) -> AHB_CONFIG {
        unsafe { <AHB_CONFIG>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Clock gate control register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "mem start addr\n\nRead-write, reset value `0`. Fields: [`R`](mem_start_addr::R), [`W`](mem_start_addr::W)."]
pub type MEM_START_ADDR = crate::Reg<mem_start_addr::MEM_START_ADDR_SPEC>;
#[doc = "mem start addr"]
pub mod mem_start_addr;
#[doc = "mem end addr\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](mem_end_addr::R), [`W`](mem_end_addr::W)."]
pub type MEM_END_ADDR = crate::Reg<mem_end_addr::MEM_END_ADDR_SPEC>;
#[doc = "mem end addr"]
pub mod mem_end_addr;
#[doc = "mem current addr\n\nRead-only, reset value `0`. Fields: [`R`](mem_current_addr::R)."]
pub type MEM_CURRENT_ADDR = crate::Reg<mem_current_addr::MEM_CURRENT_ADDR_SPEC>;
#[doc = "mem current addr"]
pub mod mem_current_addr;
#[doc = "mem addr update\n\nWrite-only, reset value `0`. Fields: [`W`](mem_addr_update::W)."]
pub type MEM_ADDR_UPDATE = crate::Reg<mem_addr_update::MEM_ADDR_UPDATE_SPEC>;
#[doc = "mem addr update"]
pub mod mem_addr_update;
#[doc = "fifo status register\n\nRead-only, reset value `0x01`. Fields: [`R`](fifo_status::R)."]
pub type FIFO_STATUS = crate::Reg<fifo_status::FIFO_STATUS_SPEC>;
#[doc = "fifo status register"]
pub mod fifo_status;
#[doc = "interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](intr_ena::R), [`W`](intr_ena::W)."]
pub type INTR_ENA = crate::Reg<intr_ena::INTR_ENA_SPEC>;
#[doc = "interrupt enable register"]
pub mod intr_ena;
#[doc = "interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](intr_raw::R)."]
pub type INTR_RAW = crate::Reg<intr_raw::INTR_RAW_SPEC>;
#[doc = "interrupt status register"]
pub mod intr_raw;
#[doc = "interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](intr_clr::W)."]
pub type INTR_CLR = crate::Reg<intr_clr::INTR_CLR_SPEC>;
#[doc = "interrupt clear register"]
pub mod intr_clr;
#[doc = "trigger register\n\nRead-write, reset value `0x0c`. Fields: [`R`](trigger::R), [`W`](trigger::W)."]
pub type TRIGGER = crate::Reg<trigger::TRIGGER_SPEC>;
#[doc = "trigger register"]
pub mod trigger;
#[doc = "trace configuration register\n\nRead-write, reset value `0`. Fields: [`R`](config::R), [`W`](config::W)."]
pub type CONFIG = crate::Reg<config::CONFIG_SPEC>;
#[doc = "trace configuration register"]
pub mod config;
#[doc = "filter control register\n\nRead-write, reset value `0`. Fields: [`R`](filter_control::R), [`W`](filter_control::W)."]
pub type FILTER_CONTROL = crate::Reg<filter_control::FILTER_CONTROL_SPEC>;
#[doc = "filter control register"]
pub mod filter_control;
#[doc = "filter match control register\n\nRead-write, reset value `0`. Fields: [`R`](filter_match_control::R), [`W`](filter_match_control::W)."]
pub type FILTER_MATCH_CONTROL = crate::Reg<filter_match_control::FILTER_MATCH_CONTROL_SPEC>;
#[doc = "filter match control register"]
pub mod filter_match_control;
#[doc = "filter comparator match control register\n\nRead-write, reset value `0`. Fields: [`R`](filter_comparator_control::R), [`W`](filter_comparator_control::W)."]
pub type FILTER_COMPARATOR_CONTROL =
    crate::Reg<filter_comparator_control::FILTER_COMPARATOR_CONTROL_SPEC>;
#[doc = "filter comparator match control register"]
pub mod filter_comparator_control;
#[doc = "primary comparator match value\n\nRead-write, reset value `0`. Fields: [`R`](filter_p_comparator_match::R), [`W`](filter_p_comparator_match::W)."]
pub type FILTER_P_COMPARATOR_MATCH =
    crate::Reg<filter_p_comparator_match::FILTER_P_COMPARATOR_MATCH_SPEC>;
#[doc = "primary comparator match value"]
pub mod filter_p_comparator_match;
#[doc = "secondary comparator match value\n\nRead-write, reset value `0`. Fields: [`R`](filter_s_comparator_match::R), [`W`](filter_s_comparator_match::W)."]
pub type FILTER_S_COMPARATOR_MATCH =
    crate::Reg<filter_s_comparator_match::FILTER_S_COMPARATOR_MATCH_SPEC>;
#[doc = "secondary comparator match value"]
pub mod filter_s_comparator_match;
#[doc = "resync configuration register\n\nRead-write, reset value `0x80`. Fields: [`R`](resync_prolonged::R), [`W`](resync_prolonged::W)."]
pub type RESYNC_PROLONGED = crate::Reg<resync_prolonged::RESYNC_PROLONGED_SPEC>;
#[doc = "resync configuration register"]
pub mod resync_prolonged;
#[doc = "AHB config register\n\nRead-write, reset value `0`. Fields: [`R`](ahb_config::R), [`W`](ahb_config::W)."]
pub type AHB_CONFIG = crate::Reg<ahb_config::AHB_CONFIG_SPEC>;
#[doc = "AHB config register"]
pub mod ahb_config;
#[doc = "Clock gate control register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "Clock gate control register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0221_1300`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
