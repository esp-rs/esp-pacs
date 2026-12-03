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
    #[doc = "0x00 - FIFO data register"]
    #[inline(always)]
    pub const fn fifo(self) -> FIFO {
        unsafe { <FIFO>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Raw interrupt status"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Masked interrupt status"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Interrupt enable bits"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Interrupt clear bits"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Clock divider configuration"]
    #[inline(always)]
    pub const fn clkdiv(self) -> CLKDIV {
        unsafe { <CLKDIV>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Rx Filter configuration"]
    #[inline(always)]
    pub const fn rx_filt(self) -> RX_FILT {
        unsafe { <RX_FILT>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - UART status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - a"]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configuration register 1"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Autobaud minimum low pulse duration register"]
    #[inline(always)]
    pub const fn lowpulse(self) -> LOWPULSE {
        unsafe { <LOWPULSE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Autobaud minimum high pulse duration register"]
    #[inline(always)]
    pub const fn highpulse(self) -> HIGHPULSE {
        unsafe { <HIGHPULSE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Autobaud edge change count register"]
    #[inline(always)]
    pub const fn rxd_cnt(self) -> RXD_CNT {
        unsafe { <RXD_CNT>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Software flow-control configuration"]
    #[inline(always)]
    pub const fn flow_conf(self) -> FLOW_CONF {
        unsafe { <FLOW_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Sleep-mode configuration"]
    #[inline(always)]
    pub const fn sleep_conf(self) -> SLEEP_CONF {
        unsafe { <SLEEP_CONF>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Software flow-control character configuration"]
    #[inline(always)]
    pub const fn swfc_conf0(self) -> SWFC_CONF0 {
        unsafe { <SWFC_CONF0>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Software flow-control character configuration"]
    #[inline(always)]
    pub const fn swfc_conf1(self) -> SWFC_CONF1 {
        unsafe { <SWFC_CONF1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Tx Break character configuration"]
    #[inline(always)]
    pub const fn txbrk_conf(self) -> TXBRK_CONF {
        unsafe { <TXBRK_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Frame-end idle configuration"]
    #[inline(always)]
    pub const fn idle_conf(self) -> IDLE_CONF {
        unsafe { <IDLE_CONF>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - RS485 mode configuration"]
    #[inline(always)]
    pub const fn rs485_conf(self) -> RS485_CONF {
        unsafe { <RS485_CONF>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Pre-sequence timing configuration"]
    #[inline(always)]
    pub const fn at_cmd_precnt(self) -> AT_CMD_PRECNT {
        unsafe { <AT_CMD_PRECNT>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Post-sequence timing configuration"]
    #[inline(always)]
    pub const fn at_cmd_postcnt(self) -> AT_CMD_POSTCNT {
        unsafe { <AT_CMD_POSTCNT>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Timeout configuration"]
    #[inline(always)]
    pub const fn at_cmd_gaptout(self) -> AT_CMD_GAPTOUT {
        unsafe { <AT_CMD_GAPTOUT>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - AT escape sequence detection configuration"]
    #[inline(always)]
    pub const fn at_cmd_char(self) -> AT_CMD_CHAR {
        unsafe { <AT_CMD_CHAR>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - UART threshold and allocation configuration"]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Tx-FIFO write and read offset address."]
    #[inline(always)]
    pub const fn mem_tx_status(self) -> MEM_TX_STATUS {
        unsafe { <MEM_TX_STATUS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Rx-FIFO write and read offset address."]
    #[inline(always)]
    pub const fn mem_rx_status(self) -> MEM_RX_STATUS {
        unsafe { <MEM_RX_STATUS>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - UART transmit and receive status."]
    #[inline(always)]
    pub const fn fsm_status(self) -> FSM_STATUS {
        unsafe { <FSM_STATUS>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Autobaud high pulse register"]
    #[inline(always)]
    pub const fn pospulse(self) -> POSPULSE {
        unsafe { <POSPULSE>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Autobaud low pulse register"]
    #[inline(always)]
    pub const fn negpulse(self) -> NEGPULSE {
        unsafe { <NEGPULSE>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - UART core clock configuration"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - UART Version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - UART ID register"]
    #[inline(always)]
    pub const fn id(self) -> ID {
        unsafe { <ID>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
}
#[doc = "FIFO data register\n\nRead-write, reset value `0`. Fields: [`R`](fifo::R), [`W`](fifo::W)."]
pub type FIFO = crate::Reg<fifo::FIFO_SPEC>;
#[doc = "FIFO data register"]
pub mod fifo;
#[doc = "Raw interrupt status\n\nRead-write, reset value `0x02`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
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
#[doc = "Clock divider configuration\n\nRead-write, reset value `0x02b6`. Fields: [`R`](clkdiv::R), [`W`](clkdiv::W)."]
pub type CLKDIV = crate::Reg<clkdiv::CLKDIV_SPEC>;
#[doc = "Clock divider configuration"]
pub mod clkdiv;
#[doc = "Rx Filter configuration\n\nRead-write, reset value `0x08`. Fields: [`R`](rx_filt::R), [`W`](rx_filt::W)."]
pub type RX_FILT = crate::Reg<rx_filt::RX_FILT_SPEC>;
#[doc = "Rx Filter configuration"]
pub mod rx_filt;
#[doc = "UART status register\n\nRead-only, reset value `0xe000_c000`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "UART status register"]
pub mod status;
#[doc = "a\n\nRead-write, reset value `0x1000_001c`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = "a"]
pub mod conf0;
#[doc = "Configuration register 1\n\nRead-write, reset value `0xc060`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "Configuration register 1"]
pub mod conf1;
#[doc = "Autobaud minimum low pulse duration register\n\nRead-only, reset value `0x0fff`. Fields: [`R`](lowpulse::R)."]
pub type LOWPULSE = crate::Reg<lowpulse::LOWPULSE_SPEC>;
#[doc = "Autobaud minimum low pulse duration register"]
pub mod lowpulse;
#[doc = "Autobaud minimum high pulse duration register\n\nRead-only, reset value `0x0fff`. Fields: [`R`](highpulse::R)."]
pub type HIGHPULSE = crate::Reg<highpulse::HIGHPULSE_SPEC>;
#[doc = "Autobaud minimum high pulse duration register"]
pub mod highpulse;
#[doc = "Autobaud edge change count register\n\nRead-only, reset value `0`. Fields: [`R`](rxd_cnt::R)."]
pub type RXD_CNT = crate::Reg<rxd_cnt::RXD_CNT_SPEC>;
#[doc = "Autobaud edge change count register"]
pub mod rxd_cnt;
#[doc = "Software flow-control configuration\n\nRead-write, reset value `0`. Fields: [`R`](flow_conf::R), [`W`](flow_conf::W)."]
pub type FLOW_CONF = crate::Reg<flow_conf::FLOW_CONF_SPEC>;
#[doc = "Software flow-control configuration"]
pub mod flow_conf;
#[doc = "Sleep-mode configuration\n\nRead-write, reset value `0xf0`. Fields: [`R`](sleep_conf::R), [`W`](sleep_conf::W)."]
pub type SLEEP_CONF = crate::Reg<sleep_conf::SLEEP_CONF_SPEC>;
#[doc = "Sleep-mode configuration"]
pub mod sleep_conf;
#[doc = "Software flow-control character configuration\n\nRead-write, reset value `0x26e0`. Fields: [`R`](swfc_conf0::R), [`W`](swfc_conf0::W)."]
pub type SWFC_CONF0 = crate::Reg<swfc_conf0::SWFC_CONF0_SPEC>;
#[doc = "Software flow-control character configuration"]
pub mod swfc_conf0;
#[doc = "Software flow-control character configuration\n\nRead-write, reset value `0x2200`. Fields: [`R`](swfc_conf1::R), [`W`](swfc_conf1::W)."]
pub type SWFC_CONF1 = crate::Reg<swfc_conf1::SWFC_CONF1_SPEC>;
#[doc = "Software flow-control character configuration"]
pub mod swfc_conf1;
#[doc = "Tx Break character configuration\n\nRead-write, reset value `0x0a`. Fields: [`R`](txbrk_conf::R), [`W`](txbrk_conf::W)."]
pub type TXBRK_CONF = crate::Reg<txbrk_conf::TXBRK_CONF_SPEC>;
#[doc = "Tx Break character configuration"]
pub mod txbrk_conf;
#[doc = "Frame-end idle configuration\n\nRead-write, reset value `0x0004_0100`. Fields: [`R`](idle_conf::R), [`W`](idle_conf::W)."]
pub type IDLE_CONF = crate::Reg<idle_conf::IDLE_CONF_SPEC>;
#[doc = "Frame-end idle configuration"]
pub mod idle_conf;
#[doc = "RS485 mode configuration\n\nRead-write, reset value `0`. Fields: [`R`](rs485_conf::R), [`W`](rs485_conf::W)."]
pub type RS485_CONF = crate::Reg<rs485_conf::RS485_CONF_SPEC>;
#[doc = "RS485 mode configuration"]
pub mod rs485_conf;
#[doc = "Pre-sequence timing configuration\n\nRead-write, reset value `0x0901`. Fields: [`R`](at_cmd_precnt::R), [`W`](at_cmd_precnt::W)."]
pub type AT_CMD_PRECNT = crate::Reg<at_cmd_precnt::AT_CMD_PRECNT_SPEC>;
#[doc = "Pre-sequence timing configuration"]
pub mod at_cmd_precnt;
#[doc = "Post-sequence timing configuration\n\nRead-write, reset value `0x0901`. Fields: [`R`](at_cmd_postcnt::R), [`W`](at_cmd_postcnt::W)."]
pub type AT_CMD_POSTCNT = crate::Reg<at_cmd_postcnt::AT_CMD_POSTCNT_SPEC>;
#[doc = "Post-sequence timing configuration"]
pub mod at_cmd_postcnt;
#[doc = "Timeout configuration\n\nRead-write, reset value `0x0b`. Fields: [`R`](at_cmd_gaptout::R), [`W`](at_cmd_gaptout::W)."]
pub type AT_CMD_GAPTOUT = crate::Reg<at_cmd_gaptout::AT_CMD_GAPTOUT_SPEC>;
#[doc = "Timeout configuration"]
pub mod at_cmd_gaptout;
#[doc = "AT escape sequence detection configuration\n\nRead-write, reset value `0x032b`. Fields: [`R`](at_cmd_char::R), [`W`](at_cmd_char::W)."]
pub type AT_CMD_CHAR = crate::Reg<at_cmd_char::AT_CMD_CHAR_SPEC>;
#[doc = "AT escape sequence detection configuration"]
pub mod at_cmd_char;
#[doc = "UART threshold and allocation configuration\n\nRead-write, reset value `0x000a_0012`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "UART threshold and allocation configuration"]
pub mod mem_conf;
#[doc = "Tx-FIFO write and read offset address.\n\nRead-only, reset value `0`. Fields: [`R`](mem_tx_status::R)."]
pub type MEM_TX_STATUS = crate::Reg<mem_tx_status::MEM_TX_STATUS_SPEC>;
#[doc = "Tx-FIFO write and read offset address."]
pub mod mem_tx_status;
#[doc = "Rx-FIFO write and read offset address.\n\nRead-only, reset value `0x0008_0100`. Fields: [`R`](mem_rx_status::R)."]
pub type MEM_RX_STATUS = crate::Reg<mem_rx_status::MEM_RX_STATUS_SPEC>;
#[doc = "Rx-FIFO write and read offset address."]
pub mod mem_rx_status;
#[doc = "UART transmit and receive status.\n\nRead-only, reset value `0`. Fields: [`R`](fsm_status::R)."]
pub type FSM_STATUS = crate::Reg<fsm_status::FSM_STATUS_SPEC>;
#[doc = "UART transmit and receive status."]
pub mod fsm_status;
#[doc = "Autobaud high pulse register\n\nRead-only, reset value `0x0fff`. Fields: [`R`](pospulse::R)."]
pub type POSPULSE = crate::Reg<pospulse::POSPULSE_SPEC>;
#[doc = "Autobaud high pulse register"]
pub mod pospulse;
#[doc = "Autobaud low pulse register\n\nRead-only, reset value `0x0fff`. Fields: [`R`](negpulse::R)."]
pub type NEGPULSE = crate::Reg<negpulse::NEGPULSE_SPEC>;
#[doc = "Autobaud low pulse register"]
pub mod negpulse;
#[doc = "UART core clock configuration\n\nRead-write, reset value `0x0370_1000`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "UART core clock configuration"]
pub mod clk_conf;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "UART ID register\n\nRead-write, reset value `0x4000_0500`. Fields: [`R`](id::R), [`W`](id::W)."]
pub type ID = crate::Reg<id::ID_SPEC>;
#[doc = "UART ID register"]
pub mod id;
