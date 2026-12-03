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
    #[doc = "0x00 - Mode Register"]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Command Register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt Register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt Enable Register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x18 - Bus Timing Register 0"]
    #[inline(always)]
    pub const fn bus_timing_0(self) -> BUS_TIMING_0 {
        unsafe { <BUS_TIMING_0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Bus Timing Register 1"]
    #[inline(always)]
    pub const fn bus_timing_1(self) -> BUS_TIMING_1 {
        unsafe { <BUS_TIMING_1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x2c - Arbitration Lost Capture Register"]
    #[inline(always)]
    pub const fn arb_lost_cap(self) -> ARB_LOST_CAP {
        unsafe { <ARB_LOST_CAP>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Error Code Capture Register"]
    #[inline(always)]
    pub const fn err_code_cap(self) -> ERR_CODE_CAP {
        unsafe { <ERR_CODE_CAP>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Error Warning Limit Register"]
    #[inline(always)]
    pub const fn err_warning_limit(self) -> ERR_WARNING_LIMIT {
        unsafe { <ERR_WARNING_LIMIT>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Receive Error Counter Register"]
    #[inline(always)]
    pub const fn rx_err_cnt(self) -> RX_ERR_CNT {
        unsafe { <RX_ERR_CNT>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Transmit Error Counter Register"]
    #[inline(always)]
    pub const fn tx_err_cnt(self) -> TX_ERR_CNT {
        unsafe { <TX_ERR_CNT>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40..0x74 - Data register %s"]
    #[inline(always)]
    pub const fn data(self, n: usize) -> DATA {
        #[allow(clippy::no_effect)]
        [(); 13][n];
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x74 - Data register %s"]
    #[inline(always)]
    pub fn data_iter(self) -> crate::ArrayIter<DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 13) }
    }
    #[doc = "0x74 - Receive Message Counter Register"]
    #[inline(always)]
    pub const fn rx_message_cnt(self) -> RX_MESSAGE_CNT {
        unsafe { <RX_MESSAGE_CNT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x7c - Clock Divider register"]
    #[inline(always)]
    pub const fn clock_divider(self) -> CLOCK_DIVIDER {
        unsafe { <CLOCK_DIVIDER>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
}
#[doc = "Mode Register\n\nRead-write, reset value `0x01`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "Mode Register"]
pub mod mode;
#[doc = "Command Register\n\nWrite-only, reset value `0`. Fields: [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "Command Register"]
pub mod cmd;
#[doc = "Status register\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "Status register"]
pub mod status;
#[doc = "Interrupt Register\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt Register"]
pub mod int_raw;
#[doc = "Interrupt Enable Register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt Enable Register"]
pub mod int_ena;
#[doc = "Bus Timing Register 0\n\nRead-write, reset value `0`. Fields: [`R`](bus_timing_0::R), [`W`](bus_timing_0::W)."]
pub type BUS_TIMING_0 = crate::Reg<bus_timing_0::BUS_TIMING_0_SPEC>;
#[doc = "Bus Timing Register 0"]
pub mod bus_timing_0;
#[doc = "Bus Timing Register 1\n\nRead-write, reset value `0`. Fields: [`R`](bus_timing_1::R), [`W`](bus_timing_1::W)."]
pub type BUS_TIMING_1 = crate::Reg<bus_timing_1::BUS_TIMING_1_SPEC>;
#[doc = "Bus Timing Register 1"]
pub mod bus_timing_1;
#[doc = "Arbitration Lost Capture Register\n\nRead-only, reset value `0`. Fields: [`R`](arb_lost_cap::R)."]
pub type ARB_LOST_CAP = crate::Reg<arb_lost_cap::ARB_LOST_CAP_SPEC>;
#[doc = "Arbitration Lost Capture Register"]
pub mod arb_lost_cap;
#[doc = "Error Code Capture Register\n\nRead-only, reset value `0`. Fields: [`R`](err_code_cap::R)."]
pub type ERR_CODE_CAP = crate::Reg<err_code_cap::ERR_CODE_CAP_SPEC>;
#[doc = "Error Code Capture Register"]
pub mod err_code_cap;
#[doc = "Error Warning Limit Register\n\nRead-write, reset value `0x60`. Fields: [`R`](err_warning_limit::R), [`W`](err_warning_limit::W)."]
pub type ERR_WARNING_LIMIT = crate::Reg<err_warning_limit::ERR_WARNING_LIMIT_SPEC>;
#[doc = "Error Warning Limit Register"]
pub mod err_warning_limit;
#[doc = "Receive Error Counter Register\n\nRead-write, reset value `0`. Fields: [`R`](rx_err_cnt::R), [`W`](rx_err_cnt::W)."]
pub type RX_ERR_CNT = crate::Reg<rx_err_cnt::RX_ERR_CNT_SPEC>;
#[doc = "Receive Error Counter Register"]
pub mod rx_err_cnt;
#[doc = "Transmit Error Counter Register\n\nRead-write, reset value `0`. Fields: [`R`](tx_err_cnt::R), [`W`](tx_err_cnt::W)."]
pub type TX_ERR_CNT = crate::Reg<tx_err_cnt::TX_ERR_CNT_SPEC>;
#[doc = "Transmit Error Counter Register"]
pub mod tx_err_cnt;
#[doc = "Data register %s\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "Data register %s"]
pub mod data;
#[doc = "Receive Message Counter Register\n\nRead-only, reset value `0`. Fields: [`R`](rx_message_cnt::R)."]
pub type RX_MESSAGE_CNT = crate::Reg<rx_message_cnt::RX_MESSAGE_CNT_SPEC>;
#[doc = "Receive Message Counter Register"]
pub mod rx_message_cnt;
#[doc = "Clock Divider register\n\nRead-write, reset value `0`. Fields: [`R`](clock_divider::R), [`W`](clock_divider::W)."]
pub type CLOCK_DIVIDER = crate::Reg<clock_divider::CLOCK_DIVIDER_SPEC>;
#[doc = "Clock Divider register"]
pub mod clock_divider;
