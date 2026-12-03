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
    #[doc = "0x00 - TWAI mode register."]
    #[inline(always)]
    pub const fn mode(self) -> MODE {
        unsafe { <MODE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - TWAI command register."]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - TWAI status register."]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt signals' register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x18 - Bit timing configuration register 0."]
    #[inline(always)]
    pub const fn bus_timing_0(self) -> BUS_TIMING_0 {
        unsafe { <BUS_TIMING_0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Bit timing configuration register 1."]
    #[inline(always)]
    pub const fn bus_timing_1(self) -> BUS_TIMING_1 {
        unsafe { <BUS_TIMING_1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x2c - TWAI arbiter lost capture register."]
    #[inline(always)]
    pub const fn arb_lost_cap(self) -> ARB_LOST_CAP {
        unsafe { <ARB_LOST_CAP>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - TWAI error info capture register."]
    #[inline(always)]
    pub const fn err_code_cap(self) -> ERR_CODE_CAP {
        unsafe { <ERR_CODE_CAP>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - TWAI error threshold configuration register."]
    #[inline(always)]
    pub const fn err_warning_limit(self) -> ERR_WARNING_LIMIT {
        unsafe { <ERR_WARNING_LIMIT>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Rx error counter register."]
    #[inline(always)]
    pub const fn rx_err_cnt(self) -> RX_ERR_CNT {
        unsafe { <RX_ERR_CNT>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Tx error counter register."]
    #[inline(always)]
    pub const fn tx_err_cnt(self) -> TX_ERR_CNT {
        unsafe { <TX_ERR_CNT>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40..0x74 - Data register %s."]
    #[inline(always)]
    pub const fn data(self, n: usize) -> DATA {
        #[allow(clippy::no_effect)]
        [(); 13][n];
        unsafe { <DATA>::from_ptr(self.ptr.wrapping_add(64 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x40..0x74 - Data register %s."]
    #[inline(always)]
    pub fn data_iter(self) -> crate::ArrayIter<DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(64), 4, 13) }
    }
    #[doc = "0x74 - Received message counter register."]
    #[inline(always)]
    pub const fn rx_message_cnt(self) -> RX_MESSAGE_CNT {
        unsafe { <RX_MESSAGE_CNT>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x7c - Clock divider register."]
    #[inline(always)]
    pub const fn clock_divider(self) -> CLOCK_DIVIDER {
        unsafe { <CLOCK_DIVIDER>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Software configure standby pin directly."]
    #[inline(always)]
    pub const fn sw_standby_cfg(self) -> SW_STANDBY_CFG {
        unsafe { <SW_STANDBY_CFG>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Hardware configure standby pin."]
    #[inline(always)]
    pub const fn hw_cfg(self) -> HW_CFG {
        unsafe { <HW_CFG>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Configure standby counter."]
    #[inline(always)]
    pub const fn hw_standby_cnt(self) -> HW_STANDBY_CNT {
        unsafe { <HW_STANDBY_CNT>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Configure idle interrupt counter."]
    #[inline(always)]
    pub const fn idle_intr_cnt(self) -> IDLE_INTR_CNT {
        unsafe { <IDLE_INTR_CNT>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - ECO configuration register."]
    #[inline(always)]
    pub const fn eco_cfg(self) -> ECO_CFG {
        unsafe { <ECO_CFG>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Timestamp data register"]
    #[inline(always)]
    pub const fn timestamp_data(self) -> TIMESTAMP_DATA {
        unsafe { <TIMESTAMP_DATA>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Timestamp configuration register"]
    #[inline(always)]
    pub const fn timestamp_prescaler(self) -> TIMESTAMP_PRESCALER {
        unsafe { <TIMESTAMP_PRESCALER>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Timestamp configuration register"]
    #[inline(always)]
    pub const fn timestamp_cfg(self) -> TIMESTAMP_CFG {
        unsafe { <TIMESTAMP_CFG>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
}
#[doc = "TWAI mode register.\n\nRead-write, reset value `0x01`. Fields: [`R`](mode::R), [`W`](mode::W)."]
pub type MODE = crate::Reg<mode::MODE_SPEC>;
#[doc = "TWAI mode register."]
pub mod mode;
#[doc = "TWAI command register.\n\nWrite-only, reset value `0`. Fields: [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "TWAI command register."]
pub mod cmd;
#[doc = "TWAI status register.\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "TWAI status register."]
pub mod status;
#[doc = "Interrupt signals' register.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Interrupt signals' register."]
pub mod int_raw;
#[doc = "Interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Interrupt enable register."]
pub mod int_ena;
#[doc = "Bit timing configuration register 0.\n\nRead-write, reset value `0`. Fields: [`R`](bus_timing_0::R), [`W`](bus_timing_0::W)."]
pub type BUS_TIMING_0 = crate::Reg<bus_timing_0::BUS_TIMING_0_SPEC>;
#[doc = "Bit timing configuration register 0."]
pub mod bus_timing_0;
#[doc = "Bit timing configuration register 1.\n\nRead-write, reset value `0`. Fields: [`R`](bus_timing_1::R), [`W`](bus_timing_1::W)."]
pub type BUS_TIMING_1 = crate::Reg<bus_timing_1::BUS_TIMING_1_SPEC>;
#[doc = "Bit timing configuration register 1."]
pub mod bus_timing_1;
#[doc = "TWAI arbiter lost capture register.\n\nRead-only, reset value `0`. Fields: [`R`](arb_lost_cap::R)."]
pub type ARB_LOST_CAP = crate::Reg<arb_lost_cap::ARB_LOST_CAP_SPEC>;
#[doc = "TWAI arbiter lost capture register."]
pub mod arb_lost_cap;
#[doc = "TWAI error info capture register.\n\nRead-only, reset value `0`. Fields: [`R`](err_code_cap::R)."]
pub type ERR_CODE_CAP = crate::Reg<err_code_cap::ERR_CODE_CAP_SPEC>;
#[doc = "TWAI error info capture register."]
pub mod err_code_cap;
#[doc = "TWAI error threshold configuration register.\n\nRead-write, reset value `0x60`. Fields: [`R`](err_warning_limit::R), [`W`](err_warning_limit::W)."]
pub type ERR_WARNING_LIMIT = crate::Reg<err_warning_limit::ERR_WARNING_LIMIT_SPEC>;
#[doc = "TWAI error threshold configuration register."]
pub mod err_warning_limit;
#[doc = "Rx error counter register.\n\nRead-write, reset value `0`. Fields: [`R`](rx_err_cnt::R), [`W`](rx_err_cnt::W)."]
pub type RX_ERR_CNT = crate::Reg<rx_err_cnt::RX_ERR_CNT_SPEC>;
#[doc = "Rx error counter register."]
pub mod rx_err_cnt;
#[doc = "Tx error counter register.\n\nRead-write, reset value `0`. Fields: [`R`](tx_err_cnt::R), [`W`](tx_err_cnt::W)."]
pub type TX_ERR_CNT = crate::Reg<tx_err_cnt::TX_ERR_CNT_SPEC>;
#[doc = "Tx error counter register."]
pub mod tx_err_cnt;
#[doc = "Data register %s.\n\nRead-write, reset value `0`. Fields: [`R`](data::R), [`W`](data::W)."]
pub type DATA = crate::Reg<data::DATA_SPEC>;
#[doc = "Data register %s."]
pub mod data;
#[doc = "Received message counter register.\n\nRead-only, reset value `0`. Fields: [`R`](rx_message_cnt::R)."]
pub type RX_MESSAGE_CNT = crate::Reg<rx_message_cnt::RX_MESSAGE_CNT_SPEC>;
#[doc = "Received message counter register."]
pub mod rx_message_cnt;
#[doc = "Clock divider register.\n\nRead-write, reset value `0`. Fields: [`R`](clock_divider::R), [`W`](clock_divider::W)."]
pub type CLOCK_DIVIDER = crate::Reg<clock_divider::CLOCK_DIVIDER_SPEC>;
#[doc = "Clock divider register."]
pub mod clock_divider;
#[doc = "Software configure standby pin directly.\n\nRead-write, reset value `0x02`. Fields: [`R`](sw_standby_cfg::R), [`W`](sw_standby_cfg::W)."]
pub type SW_STANDBY_CFG = crate::Reg<sw_standby_cfg::SW_STANDBY_CFG_SPEC>;
#[doc = "Software configure standby pin directly."]
pub mod sw_standby_cfg;
#[doc = "Hardware configure standby pin.\n\nRead-write, reset value `0`. Fields: [`R`](hw_cfg::R), [`W`](hw_cfg::W)."]
pub type HW_CFG = crate::Reg<hw_cfg::HW_CFG_SPEC>;
#[doc = "Hardware configure standby pin."]
pub mod hw_cfg;
#[doc = "Configure standby counter.\n\nRead-write, reset value `0x01`. Fields: [`R`](hw_standby_cnt::R), [`W`](hw_standby_cnt::W)."]
pub type HW_STANDBY_CNT = crate::Reg<hw_standby_cnt::HW_STANDBY_CNT_SPEC>;
#[doc = "Configure standby counter."]
pub mod hw_standby_cnt;
#[doc = "Configure idle interrupt counter.\n\nRead-write, reset value `0x01`. Fields: [`R`](idle_intr_cnt::R), [`W`](idle_intr_cnt::W)."]
pub type IDLE_INTR_CNT = crate::Reg<idle_intr_cnt::IDLE_INTR_CNT_SPEC>;
#[doc = "Configure idle interrupt counter."]
pub mod idle_intr_cnt;
#[doc = "ECO configuration register.\n\nRead-write, reset value `0x02`. Fields: [`R`](eco_cfg::R), [`W`](eco_cfg::W)."]
pub type ECO_CFG = crate::Reg<eco_cfg::ECO_CFG_SPEC>;
#[doc = "ECO configuration register."]
pub mod eco_cfg;
#[doc = "Timestamp data register\n\nRead-only, reset value `0`. Fields: [`R`](timestamp_data::R)."]
pub type TIMESTAMP_DATA = crate::Reg<timestamp_data::TIMESTAMP_DATA_SPEC>;
#[doc = "Timestamp data register"]
pub mod timestamp_data;
#[doc = "Timestamp configuration register\n\nRead-write, reset value `0x1f`. Fields: [`R`](timestamp_prescaler::R), [`W`](timestamp_prescaler::W)."]
pub type TIMESTAMP_PRESCALER = crate::Reg<timestamp_prescaler::TIMESTAMP_PRESCALER_SPEC>;
#[doc = "Timestamp configuration register"]
pub mod timestamp_prescaler;
#[doc = "Timestamp configuration register\n\nRead-write, reset value `0`. Fields: [`R`](timestamp_cfg::R), [`W`](timestamp_cfg::W)."]
pub type TIMESTAMP_CFG = crate::Reg<timestamp_cfg::TIMESTAMP_CFG_SPEC>;
#[doc = "Timestamp configuration register"]
pub mod timestamp_cfg;
