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
    #[doc = "0x00..0x10 - The read and write data register for CHANNEL%s by apb fifo access."]
    #[inline(always)]
    pub const fn chdata(self, n: usize) -> CHDATA {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHDATA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x10 - The read and write data register for CHANNEL%s by apb fifo access."]
    #[inline(always)]
    pub fn chdata_iter(self) -> crate::ArrayIter<CHDATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 4) }
    }
    #[doc = "0x10..0x20 - Channel %s configure register 0"]
    #[inline(always)]
    pub const fn chconf0(self, n: usize) -> CHCONF0 {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHCONF0>::from_ptr(self.ptr.wrapping_add(16 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x10..0x20 - Channel %s configure register 0"]
    #[inline(always)]
    pub fn chconf0_iter(self) -> crate::ArrayIter<CHCONF0> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(16), 8, 4) }
    }
    #[doc = "0x14..0x24 - Channel %s configure register 1"]
    #[inline(always)]
    pub const fn chconf1(self, n: usize) -> CHCONF1 {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHCONF1>::from_ptr(self.ptr.wrapping_add(20 + n * 8).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x14..0x24 - Channel %s configure register 1"]
    #[inline(always)]
    pub fn chconf1_iter(self) -> crate::ArrayIter<CHCONF1> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(20), 8, 4) }
    }
    #[doc = "0x30..0x40 - Channel %s status register"]
    #[inline(always)]
    pub const fn chstatus(self, n: usize) -> CHSTATUS {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHSTATUS>::from_ptr(self.ptr.wrapping_add(48 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x30..0x40 - Channel %s status register"]
    #[inline(always)]
    pub fn chstatus_iter(self) -> crate::ArrayIter<CHSTATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(48), 4, 4) }
    }
    #[doc = "0x40..0x50 - Channel %s address register"]
    #[inline(always)]
    pub const fn chaddr(self, n: usize) -> CHADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHADDR>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x50 - Channel %s address register"]
    #[inline(always)]
    pub fn chaddr_iter(self) -> crate::ArrayIter<CHADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 4) }
    }
    #[doc = "0x50 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60..0x70 - Channel %s duty cycle configuration register"]
    #[inline(always)]
    pub const fn chcarrier_duty(self, n: usize) -> CHCARRIER_DUTY {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CHCARRIER_DUTY>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x70 - Channel %s duty cycle configuration register"]
    #[inline(always)]
    pub fn chcarrier_duty_iter(self) -> crate::ArrayIter<CHCARRIER_DUTY> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 4) }
    }
    #[doc = "0x70..0x80 - Channel %s Tx event configuration register"]
    #[inline(always)]
    pub const fn ch_tx_lim(self, n: usize) -> CH_TX_LIM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CH_TX_LIM>::from_ptr(self.ptr.wrapping_add(112 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x80 - Channel %s Tx event configuration register"]
    #[inline(always)]
    pub fn ch_tx_lim_iter(self) -> crate::ArrayIter<CH_TX_LIM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(112), 4, 4) }
    }
    #[doc = "0x80 - RMT apb configuration register"]
    #[inline(always)]
    pub const fn apb_conf(self) -> APB_CONF {
        unsafe { <APB_CONF>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - RMT TX synchronous register"]
    #[inline(always)]
    pub const fn tx_sim(self) -> TX_SIM {
        unsafe { <TX_SIM>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - RMT clock divider reset register"]
    #[inline(always)]
    pub const fn ref_cnt_rst(self) -> REF_CNT_RST {
        unsafe { <REF_CNT_RST>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c..0x9c - Channel %s carrier remove register"]
    #[inline(always)]
    pub const fn ch_rx_carrier_rm(self, n: usize) -> CH_RX_CARRIER_RM {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CH_RX_CARRIER_RM>::from_ptr(self.ptr.wrapping_add(140 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x8c..0x9c - Channel %s carrier remove register"]
    #[inline(always)]
    pub fn ch_rx_carrier_rm_iter(self) -> crate::ArrayIter<CH_RX_CARRIER_RM> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(140), 4, 4) }
    }
    #[doc = "0xfc - RMT version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "The read and write data register for CHANNEL%s by apb fifo access.\n\nRead-write, reset value `0`. Fields: [`R`](chdata::R), [`W`](chdata::W)."]
pub type CHDATA = crate::Reg<chdata::CHDATA_SPEC>;
#[doc = "The read and write data register for CHANNEL%s by apb fifo access."]
pub mod chdata;
#[doc = "Channel %s configure register 0\n\nRead-write, reset value `0x3910_0002`. Fields: [`R`](chconf0::R), [`W`](chconf0::W)."]
pub type CHCONF0 = crate::Reg<chconf0::CHCONF0_SPEC>;
#[doc = "Channel %s configure register 0"]
pub mod chconf0;
#[doc = "Channel %s configure register 1\n\nRead-write, reset value `0x0f20`. Fields: [`R`](chconf1::R), [`W`](chconf1::W)."]
pub type CHCONF1 = crate::Reg<chconf1::CHCONF1_SPEC>;
#[doc = "Channel %s configure register 1"]
pub mod chconf1;
#[doc = "Channel %s status register\n\nRead-only, reset value `0`. Fields: [`R`](chstatus::R)."]
pub type CHSTATUS = crate::Reg<chstatus::CHSTATUS_SPEC>;
#[doc = "Channel %s status register"]
pub mod chstatus;
#[doc = "Channel %s address register\n\nRead-only, reset value `0`. Fields: [`R`](chaddr::R)."]
pub type CHADDR = crate::Reg<chaddr::CHADDR_SPEC>;
#[doc = "Channel %s address register"]
pub mod chaddr;
#[doc = "Raw interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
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
#[doc = "Channel %s duty cycle configuration register\n\nRead-write, reset value `0x0040_0040`. Fields: [`R`](chcarrier_duty::R), [`W`](chcarrier_duty::W)."]
pub type CHCARRIER_DUTY = crate::Reg<chcarrier_duty::CHCARRIER_DUTY_SPEC>;
#[doc = "Channel %s duty cycle configuration register"]
pub mod chcarrier_duty;
#[doc = "Channel %s Tx event configuration register\n\nRead-write, reset value `0x80`. Fields: [`R`](ch_tx_lim::R), [`W`](ch_tx_lim::W)."]
pub type CH_TX_LIM = crate::Reg<ch_tx_lim::CH_TX_LIM_SPEC>;
#[doc = "Channel %s Tx event configuration register"]
pub mod ch_tx_lim;
#[doc = "RMT apb configuration register\n\nRead-write, reset value `0x04`. Fields: [`R`](apb_conf::R), [`W`](apb_conf::W)."]
pub type APB_CONF = crate::Reg<apb_conf::APB_CONF_SPEC>;
#[doc = "RMT apb configuration register"]
pub mod apb_conf;
#[doc = "RMT TX synchronous register\n\nRead-write, reset value `0`. Fields: [`R`](tx_sim::R), [`W`](tx_sim::W)."]
pub type TX_SIM = crate::Reg<tx_sim::TX_SIM_SPEC>;
#[doc = "RMT TX synchronous register"]
pub mod tx_sim;
#[doc = "RMT clock divider reset register\n\nRead-write, reset value `0`. Fields: [`R`](ref_cnt_rst::R), [`W`](ref_cnt_rst::W)."]
pub type REF_CNT_RST = crate::Reg<ref_cnt_rst::REF_CNT_RST_SPEC>;
#[doc = "RMT clock divider reset register"]
pub mod ref_cnt_rst;
#[doc = "Channel %s carrier remove register\n\nRead-write, reset value `0`. Fields: [`R`](ch_rx_carrier_rm::R), [`W`](ch_rx_carrier_rm::W)."]
pub type CH_RX_CARRIER_RM = crate::Reg<ch_rx_carrier_rm::CH_RX_CARRIER_RM_SPEC>;
#[doc = "Channel %s carrier remove register"]
pub mod ch_rx_carrier_rm;
pub use crate::aes::{date, DATE};
