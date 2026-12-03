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
    #[doc = "0x00..0x10 - The read and write data register for channel %s by APB FIFO access."]
    #[inline(always)]
    pub const fn chdata(self, n: usize) -> CHDATA {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHDATA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - The read and write data register for channel %s by APB FIFO access."]
    #[inline(always)]
    pub fn chdata_iter(self) -> crate::ArrayIter<CHDATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 4) }
    }
    #[doc = "0x10..0x18 - Configuration register 0 for channel %s"]
    #[inline(always)]
    pub const fn ch_tx_conf0(self, n: usize) -> CH_TX_CONF0 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_TX_CONF0>::from_ptr(self.ptr.wrapping_add(16 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x18 - Configuration register 0 for channel %s"]
    #[inline(always)]
    pub fn ch_tx_conf0_iter(self) -> crate::ArrayIter<CH_TX_CONF0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 4, 2) }
    }
    #[doc = "0x18..0x20 - Configuration register 0 for channel %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CONF0` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_conf0(self, n: usize) -> CH_RX_CONF0 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_RX_CONF0>::from_ptr(self.ptr.wrapping_add(24 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x18..0x20 - Configuration register 0 for channel %s"]
    #[inline(always)]
    pub fn ch_rx_conf0_iter(self) -> crate::ArrayIter<CH_RX_CONF0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(24), 8, 2) }
    }
    #[doc = "0x1c..0x24 - Configuration register 1 for channel %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CONF1` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_conf1(self, n: usize) -> CH_RX_CONF1 {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_RX_CONF1>::from_ptr(self.ptr.wrapping_add(28 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x1c..0x24 - Configuration register 1 for channel %s"]
    #[inline(always)]
    pub fn ch_rx_conf1_iter(self) -> crate::ArrayIter<CH_RX_CONF1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(28), 8, 2) }
    }
    #[doc = "0x28..0x30 - Channel %s status register"]
    #[inline(always)]
    pub const fn ch_tx_status(self, n: usize) -> CH_TX_STATUS {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_TX_STATUS>::from_ptr(self.ptr.wrapping_add(40 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x28..0x30 - Channel %s status register"]
    #[inline(always)]
    pub fn ch_tx_status_iter(self) -> crate::ArrayIter<CH_TX_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(40), 4, 2) }
    }
    #[doc = "0x30..0x38 - Channel %s status register"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_STATUS` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_status(self, n: usize) -> CH_RX_STATUS {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_RX_STATUS>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x38 - Channel %s status register"]
    #[inline(always)]
    pub fn ch_rx_status_iter(self) -> crate::ArrayIter<CH_RX_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 2) }
    }
    #[doc = "0x38 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48..0x50 - Duty cycle configuration register for channel %s"]
    #[inline(always)]
    pub const fn chcarrier_duty(self, n: usize) -> CHCARRIER_DUTY {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CHCARRIER_DUTY>::from_ptr(self.ptr.wrapping_add(72 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x48..0x50 - Duty cycle configuration register for channel %s"]
    #[inline(always)]
    pub fn chcarrier_duty_iter(self) -> crate::ArrayIter<CHCARRIER_DUTY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(72), 4, 2) }
    }
    #[doc = "0x50..0x58 - Carrier remove register for channel %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_CARRIER_RM` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_carrier_rm(self, n: usize) -> CH_RX_CARRIER_RM {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_RX_CARRIER_RM>::from_ptr(self.ptr.wrapping_add(80 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x50..0x58 - Carrier remove register for channel %s"]
    #[inline(always)]
    pub fn ch_rx_carrier_rm_iter(self) -> crate::ArrayIter<CH_RX_CARRIER_RM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(80), 4, 2) }
    }
    #[doc = "0x58..0x60 - Configuration register for channel %s TX event"]
    #[inline(always)]
    pub const fn ch_tx_lim(self, n: usize) -> CH_TX_LIM {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_TX_LIM>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x60 - Configuration register for channel %s TX event"]
    #[inline(always)]
    pub fn ch_tx_lim_iter(self) -> crate::ArrayIter<CH_TX_LIM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 2) }
    }
    #[doc = "0x60..0x68 - Configuration register for channel %s RX event"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `CH2_RX_LIM` register.</div>"]
    #[inline(always)]
    pub const fn ch_rx_lim(self, n: usize) -> CH_RX_LIM {
        #[allow(clippy::no_effect)]
        [(); 2][n];
        unsafe { <CH_RX_LIM>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x68 - Configuration register for channel %s RX event"]
    #[inline(always)]
    pub fn ch_rx_lim_iter(self) -> crate::ArrayIter<CH_RX_LIM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 2) }
    }
    #[doc = "0x68 - Configuration register for RMT APB"]
    #[inline(always)]
    pub const fn sys_conf(self) -> SYS_CONF {
        unsafe { <SYS_CONF>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - RMT TX synchronous register"]
    #[inline(always)]
    pub const fn tx_sim(self) -> TX_SIM {
        unsafe { <TX_SIM>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - RMT clock divider reset register"]
    #[inline(always)]
    pub const fn ref_cnt_rst(self) -> REF_CNT_RST {
        unsafe { <REF_CNT_RST>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0xcc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
}
#[doc = "The read and write data register for channel %s by APB FIFO access.\n\nRead-write, reset value `0`. Fields: [`R`](chdata::R), [`W`](chdata::W)."]
pub type CHDATA = crate::Reg<chdata::CHDATA_SPEC>;
#[doc = "The read and write data register for channel %s by APB FIFO access."]
pub mod chdata;
#[doc = "Configuration register 0 for channel %s\n\nRead-write, reset value `0x0071_0200`. Fields: [`R`](ch_tx_conf0::R), [`W`](ch_tx_conf0::W)."]
pub type CH_TX_CONF0 = crate::Reg<ch_tx_conf0::CH_TX_CONF0_SPEC>;
#[doc = "Configuration register 0 for channel %s"]
pub mod ch_tx_conf0;
#[doc = "Configuration register 0 for channel %s\n\nRead-write, reset value `0x30ff_ff02`. Fields: [`R`](ch_rx_conf0::R), [`W`](ch_rx_conf0::W)."]
pub type CH_RX_CONF0 = crate::Reg<ch_rx_conf0::CH_RX_CONF0_SPEC>;
#[doc = "Configuration register 0 for channel %s"]
pub mod ch_rx_conf0;
#[doc = "Configuration register 1 for channel %s\n\nRead-write, reset value `0x01e8`. Fields: [`R`](ch_rx_conf1::R), [`W`](ch_rx_conf1::W)."]
pub type CH_RX_CONF1 = crate::Reg<ch_rx_conf1::CH_RX_CONF1_SPEC>;
#[doc = "Configuration register 1 for channel %s"]
pub mod ch_rx_conf1;
#[doc = "Channel %s status register\n\nRead-only, reset value `0`. Fields: [`R`](ch_tx_status::R)."]
pub type CH_TX_STATUS = crate::Reg<ch_tx_status::CH_TX_STATUS_SPEC>;
#[doc = "Channel %s status register"]
pub mod ch_tx_status;
#[doc = "Channel %s status register\n\nRead-only, reset value `0`. Fields: [`R`](ch_rx_status::R)."]
pub type CH_RX_STATUS = crate::Reg<ch_rx_status::CH_RX_STATUS_SPEC>;
#[doc = "Channel %s status register"]
pub mod ch_rx_status;
#[doc = "Raw interrupt status\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Raw interrupt status"]
pub mod int_raw;
#[doc = "Masked interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Masked interrupt status"]
pub mod int_st;
#[doc = "Interrupt enable bits\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable bits"]
pub mod int_ena;
#[doc = "Interrupt clear bits\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Interrupt clear bits"]
pub mod int_clr;
#[doc = "Duty cycle configuration register for channel %s\n\nRead-write, reset value `0x0040_0040`. Fields: [`R`](chcarrier_duty::R), [`W`](chcarrier_duty::W)."]
pub type CHCARRIER_DUTY = crate::Reg<chcarrier_duty::CHCARRIER_DUTY_SPEC>;
#[doc = "Duty cycle configuration register for channel %s"]
pub mod chcarrier_duty;
#[doc = "Carrier remove register for channel %s\n\nRead-write, reset value `0`. Fields: [`R`](ch_rx_carrier_rm::R), [`W`](ch_rx_carrier_rm::W)."]
pub type CH_RX_CARRIER_RM = crate::Reg<ch_rx_carrier_rm::CH_RX_CARRIER_RM_SPEC>;
#[doc = "Carrier remove register for channel %s"]
pub mod ch_rx_carrier_rm;
#[doc = "Configuration register for channel %s TX event\n\nRead-write, reset value `0x80`. Fields: [`R`](ch_tx_lim::R), [`W`](ch_tx_lim::W)."]
pub type CH_TX_LIM = crate::Reg<ch_tx_lim::CH_TX_LIM_SPEC>;
#[doc = "Configuration register for channel %s TX event"]
pub mod ch_tx_lim;
#[doc = "Configuration register for channel %s RX event\n\nRead-write, reset value `0x80`. Fields: [`R`](ch_rx_lim::R), [`W`](ch_rx_lim::W)."]
pub type CH_RX_LIM = crate::Reg<ch_rx_lim::CH_RX_LIM_SPEC>;
#[doc = "Configuration register for channel %s RX event"]
pub mod ch_rx_lim;
#[doc = "Configuration register for RMT APB\n\nRead-write, reset value `0x0500_0010`. Fields: [`R`](sys_conf::R), [`W`](sys_conf::W)."]
pub type SYS_CONF = crate::Reg<sys_conf::SYS_CONF_SPEC>;
#[doc = "Configuration register for RMT APB"]
pub mod sys_conf;
#[doc = "RMT TX synchronous register\n\nRead-write, reset value `0`. Fields: [`R`](tx_sim::R), [`W`](tx_sim::W)."]
pub type TX_SIM = crate::Reg<tx_sim::TX_SIM_SPEC>;
#[doc = "RMT TX synchronous register"]
pub mod tx_sim;
#[doc = "RMT clock divider reset register\n\nWrite-only, reset value `0`. Fields: [`W`](ref_cnt_rst::W)."]
pub type REF_CNT_RST = crate::Reg<ref_cnt_rst::REF_CNT_RST_SPEC>;
#[doc = "RMT clock divider reset register"]
pub mod ref_cnt_rst;
pub use crate::dma::{date, DATE};
