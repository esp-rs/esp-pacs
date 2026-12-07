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
    #[doc = "0x00 - "]
    #[inline(always)]
    pub const fn fifo(self) -> FIFO {
        unsafe { <FIFO>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn clkdiv(self) -> CLKDIV {
        unsafe { <CLKDIV>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn autobaud(self) -> AUTOBAUD {
        unsafe { <AUTOBAUD>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn conf0(self) -> CONF0 {
        unsafe { <CONF0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn lowpulse(self) -> LOWPULSE {
        unsafe { <LOWPULSE>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn highpulse(self) -> HIGHPULSE {
        unsafe { <HIGHPULSE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn rxd_cnt(self) -> RXD_CNT {
        unsafe { <RXD_CNT>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn flow_conf(self) -> FLOW_CONF {
        unsafe { <FLOW_CONF>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn sleep_conf(self) -> SLEEP_CONF {
        unsafe { <SLEEP_CONF>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn swfc_conf(self) -> SWFC_CONF {
        unsafe { <SWFC_CONF>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn idle_conf(self) -> IDLE_CONF {
        unsafe { <IDLE_CONF>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn rs485_conf(self) -> RS485_CONF {
        unsafe { <RS485_CONF>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn at_cmd_precnt(self) -> AT_CMD_PRECNT {
        unsafe { <AT_CMD_PRECNT>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn at_cmd_postcnt(self) -> AT_CMD_POSTCNT {
        unsafe { <AT_CMD_POSTCNT>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn at_cmd_gaptout(self) -> AT_CMD_GAPTOUT {
        unsafe { <AT_CMD_GAPTOUT>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn at_cmd_char(self) -> AT_CMD_CHAR {
        unsafe { <AT_CMD_CHAR>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn mem_tx_status(self) -> MEM_TX_STATUS {
        unsafe { <MEM_TX_STATUS>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn mem_rx_status(self) -> MEM_RX_STATUS {
        unsafe { <MEM_RX_STATUS>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn mem_cnt_status(self) -> MEM_CNT_STATUS {
        unsafe { <MEM_CNT_STATUS>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn pospulse(self) -> POSPULSE {
        unsafe { <POSPULSE>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn negpulse(self) -> NEGPULSE {
        unsafe { <NEGPULSE>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn id(self) -> ID {
        unsafe { <ID>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](fifo::R), [`W`](fifo::W)."]
pub type FIFO = crate::Reg<fifo::FIFO_SPEC>;
#[doc = ""]
pub mod fifo;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0x02b6`. Fields: [`R`](clkdiv::R), [`W`](clkdiv::W)."]
pub type CLKDIV = crate::Reg<clkdiv::CLKDIV_SPEC>;
#[doc = ""]
pub mod clkdiv;
#[doc = "Read-write, reset value `0x1000`. Fields: [`R`](autobaud::R), [`W`](autobaud::W)."]
pub type AUTOBAUD = crate::Reg<autobaud::AUTOBAUD_SPEC>;
#[doc = ""]
pub mod autobaud;
#[doc = "Read-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = ""]
pub mod status;
#[doc = "Read-write, reset value `0x0800_001c`. Fields: [`R`](conf0::R), [`W`](conf0::W)."]
pub type CONF0 = crate::Reg<conf0::CONF0_SPEC>;
#[doc = ""]
pub mod conf0;
#[doc = "Read-write, reset value `0x6060`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = ""]
pub mod conf1;
#[doc = "Read-only, reset value `0x000f_ffff`. Fields: [`R`](lowpulse::R)."]
pub type LOWPULSE = crate::Reg<lowpulse::LOWPULSE_SPEC>;
#[doc = ""]
pub mod lowpulse;
#[doc = "Read-only, reset value `0x000f_ffff`. Fields: [`R`](highpulse::R)."]
pub type HIGHPULSE = crate::Reg<highpulse::HIGHPULSE_SPEC>;
#[doc = ""]
pub mod highpulse;
#[doc = "Read-only, reset value `0`. Fields: [`R`](rxd_cnt::R)."]
pub type RXD_CNT = crate::Reg<rxd_cnt::RXD_CNT_SPEC>;
#[doc = ""]
pub mod rxd_cnt;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flow_conf::R), [`W`](flow_conf::W)."]
pub type FLOW_CONF = crate::Reg<flow_conf::FLOW_CONF_SPEC>;
#[doc = ""]
pub mod flow_conf;
#[doc = "Read-write, reset value `0xf0`. Fields: [`R`](sleep_conf::R), [`W`](sleep_conf::W)."]
pub type SLEEP_CONF = crate::Reg<sleep_conf::SLEEP_CONF_SPEC>;
#[doc = ""]
pub mod sleep_conf;
#[doc = "Read-write, reset value `0x1311_e000`. Fields: [`R`](swfc_conf::R), [`W`](swfc_conf::W)."]
pub type SWFC_CONF = crate::Reg<swfc_conf::SWFC_CONF_SPEC>;
#[doc = ""]
pub mod swfc_conf;
#[doc = "Read-write, reset value `0x00a4_0100`. Fields: [`R`](idle_conf::R), [`W`](idle_conf::W)."]
pub type IDLE_CONF = crate::Reg<idle_conf::IDLE_CONF_SPEC>;
#[doc = ""]
pub mod idle_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rs485_conf::R), [`W`](rs485_conf::W)."]
pub type RS485_CONF = crate::Reg<rs485_conf::RS485_CONF_SPEC>;
#[doc = ""]
pub mod rs485_conf;
#[doc = "Read-write, reset value `0x0018_6a00`. Fields: [`R`](at_cmd_precnt::R), [`W`](at_cmd_precnt::W)."]
pub type AT_CMD_PRECNT = crate::Reg<at_cmd_precnt::AT_CMD_PRECNT_SPEC>;
#[doc = ""]
pub mod at_cmd_precnt;
#[doc = "Read-write, reset value `0x0018_6a00`. Fields: [`R`](at_cmd_postcnt::R), [`W`](at_cmd_postcnt::W)."]
pub type AT_CMD_POSTCNT = crate::Reg<at_cmd_postcnt::AT_CMD_POSTCNT_SPEC>;
#[doc = ""]
pub mod at_cmd_postcnt;
#[doc = "Read-write, reset value `0x1e00`. Fields: [`R`](at_cmd_gaptout::R), [`W`](at_cmd_gaptout::W)."]
pub type AT_CMD_GAPTOUT = crate::Reg<at_cmd_gaptout::AT_CMD_GAPTOUT_SPEC>;
#[doc = ""]
pub mod at_cmd_gaptout;
#[doc = "Read-write, reset value `0x032b`. Fields: [`R`](at_cmd_char::R), [`W`](at_cmd_char::W)."]
pub type AT_CMD_CHAR = crate::Reg<at_cmd_char::AT_CMD_CHAR_SPEC>;
#[doc = ""]
pub mod at_cmd_char;
#[doc = "Read-write, reset value `0x88`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = ""]
pub mod mem_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](mem_tx_status::R)."]
pub type MEM_TX_STATUS = crate::Reg<mem_tx_status::MEM_TX_STATUS_SPEC>;
#[doc = ""]
pub mod mem_tx_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](mem_rx_status::R)."]
pub type MEM_RX_STATUS = crate::Reg<mem_rx_status::MEM_RX_STATUS_SPEC>;
#[doc = ""]
pub mod mem_rx_status;
#[doc = "Read-only, reset value `0`. Fields: [`R`](mem_cnt_status::R)."]
pub type MEM_CNT_STATUS = crate::Reg<mem_cnt_status::MEM_CNT_STATUS_SPEC>;
#[doc = ""]
pub mod mem_cnt_status;
#[doc = "Read-only, reset value `0x000f_ffff`. Fields: [`R`](pospulse::R)."]
pub type POSPULSE = crate::Reg<pospulse::POSPULSE_SPEC>;
#[doc = ""]
pub mod pospulse;
#[doc = "Read-only, reset value `0x000f_ffff`. Fields: [`R`](negpulse::R)."]
pub type NEGPULSE = crate::Reg<negpulse::NEGPULSE_SPEC>;
#[doc = ""]
pub mod negpulse;
pub use crate::apb_ctrl::{date, DATE};
#[doc = "Read-write, reset value `0x0500`. Fields: [`R`](id::R), [`W`](id::W)."]
pub type ID = crate::Reg<id::ID_SPEC>;
#[doc = ""]
pub mod id;
