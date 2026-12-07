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
    pub const fn clkdiv_sync(self) -> CLKDIV_SYNC {
        unsafe { <CLKDIV_SYNC>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - RX filter configuration"]
    #[inline(always)]
    pub const fn rx_filt(self) -> RX_FILT {
        unsafe { <RX_FILT>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - LP UART status register"]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Configuration register 0"]
    #[inline(always)]
    pub const fn conf0_sync(self) -> CONF0_SYNC {
        unsafe { <CONF0_SYNC>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Configuration register 1"]
    #[inline(always)]
    pub const fn conf1(self) -> CONF1 {
        unsafe { <CONF1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x2c - Hardware flow control configuration"]
    #[inline(always)]
    pub const fn hwfc_conf_sync(self) -> HWFC_CONF_SYNC {
        unsafe { <HWFC_CONF_SYNC>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - LP UART sleep configuration register 0"]
    #[inline(always)]
    pub const fn sleep_conf0(self) -> SLEEP_CONF0 {
        unsafe { <SLEEP_CONF0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - LP UART sleep configuration register 1"]
    #[inline(always)]
    pub const fn sleep_conf1(self) -> SLEEP_CONF1 {
        unsafe { <SLEEP_CONF1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - LP UART sleep configuration register 2"]
    #[inline(always)]
    pub const fn sleep_conf2(self) -> SLEEP_CONF2 {
        unsafe { <SLEEP_CONF2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Software flow control character configuration"]
    #[inline(always)]
    pub const fn swfc_conf0_sync(self) -> SWFC_CONF0_SYNC {
        unsafe { <SWFC_CONF0_SYNC>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Software flow control character configuration"]
    #[inline(always)]
    pub const fn swfc_conf1(self) -> SWFC_CONF1 {
        unsafe { <SWFC_CONF1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - TX break character configuration"]
    #[inline(always)]
    pub const fn txbrk_conf_sync(self) -> TXBRK_CONF_SYNC {
        unsafe { <TXBRK_CONF_SYNC>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Frame end idle time configuration"]
    #[inline(always)]
    pub const fn idle_conf_sync(self) -> IDLE_CONF_SYNC {
        unsafe { <IDLE_CONF_SYNC>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - RS485 mode configuration"]
    #[inline(always)]
    pub const fn delay_conf_sync(self) -> DELAY_CONF_SYNC {
        unsafe { <DELAY_CONF_SYNC>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Pre-sequence timing configuration"]
    #[inline(always)]
    pub const fn at_cmd_precnt_sync(self) -> AT_CMD_PRECNT_SYNC {
        unsafe { <AT_CMD_PRECNT_SYNC>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Post-sequence timing configuration"]
    #[inline(always)]
    pub const fn at_cmd_postcnt_sync(self) -> AT_CMD_POSTCNT_SYNC {
        unsafe { <AT_CMD_POSTCNT_SYNC>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Timeout configuration"]
    #[inline(always)]
    pub const fn at_cmd_gaptout_sync(self) -> AT_CMD_GAPTOUT_SYNC {
        unsafe { <AT_CMD_GAPTOUT_SYNC>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - AT escape sequence detection configuration"]
    #[inline(always)]
    pub const fn at_cmd_char_sync(self) -> AT_CMD_CHAR_SYNC {
        unsafe { <AT_CMD_CHAR_SYNC>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - UART memory power configuration"]
    #[inline(always)]
    pub const fn mem_conf(self) -> MEM_CONF {
        unsafe { <MEM_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - LP UART threshold and allocation configuration"]
    #[inline(always)]
    pub const fn tout_conf_sync(self) -> TOUT_CONF_SYNC {
        unsafe { <TOUT_CONF_SYNC>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - TX FIFO write and read offset address"]
    #[inline(always)]
    pub const fn mem_tx_status(self) -> MEM_TX_STATUS {
        unsafe { <MEM_TX_STATUS>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - RX FIFO write and read offset address"]
    #[inline(always)]
    pub const fn mem_rx_status(self) -> MEM_RX_STATUS {
        unsafe { <MEM_RX_STATUS>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - LP UART transmit and receive status"]
    #[inline(always)]
    pub const fn fsm_status(self) -> FSM_STATUS {
        unsafe { <FSM_STATUS>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x88 - LP UART core clock configuration"]
    #[inline(always)]
    pub const fn clk_conf(self) -> CLK_CONF {
        unsafe { <CLK_CONF>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - LP UART version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - LP UART asynchronous FIFO Status"]
    #[inline(always)]
    pub const fn afifo_status(self) -> AFIFO_STATUS {
        unsafe { <AFIFO_STATUS>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x98 - LP UART register configuration update register"]
    #[inline(always)]
    pub const fn reg_update(self) -> REG_UPDATE {
        unsafe { <REG_UPDATE>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - LP UART ID register"]
    #[inline(always)]
    pub const fn id(self) -> ID {
        unsafe { <ID>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
}
#[doc = "FIFO data register\n\nRead-only, reset value `0`. Fields: [`R`](fifo::R)."]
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
#[doc = "Clock divider configuration\n\nRead-write, reset value `0x02b6`. Fields: [`R`](clkdiv_sync::R), [`W`](clkdiv_sync::W)."]
pub type CLKDIV_SYNC = crate::Reg<clkdiv_sync::CLKDIV_SYNC_SPEC>;
#[doc = "Clock divider configuration"]
pub mod clkdiv_sync;
#[doc = "RX filter configuration\n\nRead-write, reset value `0x08`. Fields: [`R`](rx_filt::R), [`W`](rx_filt::W)."]
pub type RX_FILT = crate::Reg<rx_filt::RX_FILT_SPEC>;
#[doc = "RX filter configuration"]
pub mod rx_filt;
#[doc = "LP UART status register\n\nRead-only, reset value `0xe000_c000`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "LP UART status register"]
pub mod status;
#[doc = "Configuration register 0\n\nRead-write, reset value `0x1c`. Fields: [`R`](conf0_sync::R), [`W`](conf0_sync::W)."]
pub type CONF0_SYNC = crate::Reg<conf0_sync::CONF0_SYNC_SPEC>;
#[doc = "Configuration register 0"]
pub mod conf0_sync;
#[doc = "Configuration register 1\n\nRead-write, reset value `0x6060`. Fields: [`R`](conf1::R), [`W`](conf1::W)."]
pub type CONF1 = crate::Reg<conf1::CONF1_SPEC>;
#[doc = "Configuration register 1"]
pub mod conf1;
#[doc = "Hardware flow control configuration\n\nRead-write, reset value `0`. Fields: [`R`](hwfc_conf_sync::R), [`W`](hwfc_conf_sync::W)."]
pub type HWFC_CONF_SYNC = crate::Reg<hwfc_conf_sync::HWFC_CONF_SYNC_SPEC>;
#[doc = "Hardware flow control configuration"]
pub mod hwfc_conf_sync;
#[doc = "LP UART sleep configuration register 0\n\nRead-write, reset value `0`. Fields: [`R`](sleep_conf0::R), [`W`](sleep_conf0::W)."]
pub type SLEEP_CONF0 = crate::Reg<sleep_conf0::SLEEP_CONF0_SPEC>;
#[doc = "LP UART sleep configuration register 0"]
pub mod sleep_conf0;
#[doc = "LP UART sleep configuration register 1\n\nRead-write, reset value `0`. Fields: [`R`](sleep_conf1::R), [`W`](sleep_conf1::W)."]
pub type SLEEP_CONF1 = crate::Reg<sleep_conf1::SLEEP_CONF1_SPEC>;
#[doc = "LP UART sleep configuration register 1"]
pub mod sleep_conf1;
#[doc = "LP UART sleep configuration register 2\n\nRead-write, reset value `0x0014_20f0`. Fields: [`R`](sleep_conf2::R), [`W`](sleep_conf2::W)."]
pub type SLEEP_CONF2 = crate::Reg<sleep_conf2::SLEEP_CONF2_SPEC>;
#[doc = "LP UART sleep configuration register 2"]
pub mod sleep_conf2;
#[doc = "Software flow control character configuration\n\nRead-write, reset value `0x1311`. Fields: [`R`](swfc_conf0_sync::R), [`W`](swfc_conf0_sync::W)."]
pub type SWFC_CONF0_SYNC = crate::Reg<swfc_conf0_sync::SWFC_CONF0_SYNC_SPEC>;
#[doc = "Software flow control character configuration"]
pub mod swfc_conf0_sync;
#[doc = "Software flow control character configuration\n\nRead-write, reset value `0x6000`. Fields: [`R`](swfc_conf1::R), [`W`](swfc_conf1::W)."]
pub type SWFC_CONF1 = crate::Reg<swfc_conf1::SWFC_CONF1_SPEC>;
#[doc = "Software flow control character configuration"]
pub mod swfc_conf1;
#[doc = "TX break character configuration\n\nRead-write, reset value `0x0a`. Fields: [`R`](txbrk_conf_sync::R), [`W`](txbrk_conf_sync::W)."]
pub type TXBRK_CONF_SYNC = crate::Reg<txbrk_conf_sync::TXBRK_CONF_SYNC_SPEC>;
#[doc = "TX break character configuration"]
pub mod txbrk_conf_sync;
#[doc = "Frame end idle time configuration\n\nRead-write, reset value `0x0004_0100`. Fields: [`R`](idle_conf_sync::R), [`W`](idle_conf_sync::W)."]
pub type IDLE_CONF_SYNC = crate::Reg<idle_conf_sync::IDLE_CONF_SYNC_SPEC>;
#[doc = "Frame end idle time configuration"]
pub mod idle_conf_sync;
#[doc = "RS485 mode configuration\n\nRead-write, reset value `0`. Fields: [`R`](delay_conf_sync::R), [`W`](delay_conf_sync::W)."]
pub type DELAY_CONF_SYNC = crate::Reg<delay_conf_sync::DELAY_CONF_SYNC_SPEC>;
#[doc = "RS485 mode configuration"]
pub mod delay_conf_sync;
#[doc = "Pre-sequence timing configuration\n\nRead-write, reset value `0x0901`. Fields: [`R`](at_cmd_precnt_sync::R), [`W`](at_cmd_precnt_sync::W)."]
pub type AT_CMD_PRECNT_SYNC = crate::Reg<at_cmd_precnt_sync::AT_CMD_PRECNT_SYNC_SPEC>;
#[doc = "Pre-sequence timing configuration"]
pub mod at_cmd_precnt_sync;
#[doc = "Post-sequence timing configuration\n\nRead-write, reset value `0x0901`. Fields: [`R`](at_cmd_postcnt_sync::R), [`W`](at_cmd_postcnt_sync::W)."]
pub type AT_CMD_POSTCNT_SYNC = crate::Reg<at_cmd_postcnt_sync::AT_CMD_POSTCNT_SYNC_SPEC>;
#[doc = "Post-sequence timing configuration"]
pub mod at_cmd_postcnt_sync;
#[doc = "Timeout configuration\n\nRead-write, reset value `0x0b`. Fields: [`R`](at_cmd_gaptout_sync::R), [`W`](at_cmd_gaptout_sync::W)."]
pub type AT_CMD_GAPTOUT_SYNC = crate::Reg<at_cmd_gaptout_sync::AT_CMD_GAPTOUT_SYNC_SPEC>;
#[doc = "Timeout configuration"]
pub mod at_cmd_gaptout_sync;
#[doc = "AT escape sequence detection configuration\n\nRead-write, reset value `0x032b`. Fields: [`R`](at_cmd_char_sync::R), [`W`](at_cmd_char_sync::W)."]
pub type AT_CMD_CHAR_SYNC = crate::Reg<at_cmd_char_sync::AT_CMD_CHAR_SYNC_SPEC>;
#[doc = "AT escape sequence detection configuration"]
pub mod at_cmd_char_sync;
#[doc = "UART memory power configuration\n\nRead-write, reset value `0`. Fields: [`R`](mem_conf::R), [`W`](mem_conf::W)."]
pub type MEM_CONF = crate::Reg<mem_conf::MEM_CONF_SPEC>;
#[doc = "UART memory power configuration"]
pub mod mem_conf;
#[doc = "LP UART threshold and allocation configuration\n\nRead-write, reset value `0x28`. Fields: [`R`](tout_conf_sync::R), [`W`](tout_conf_sync::W)."]
pub type TOUT_CONF_SYNC = crate::Reg<tout_conf_sync::TOUT_CONF_SYNC_SPEC>;
#[doc = "LP UART threshold and allocation configuration"]
pub mod tout_conf_sync;
#[doc = "TX FIFO write and read offset address\n\nRead-only, reset value `0`. Fields: [`R`](mem_tx_status::R)."]
pub type MEM_TX_STATUS = crate::Reg<mem_tx_status::MEM_TX_STATUS_SPEC>;
#[doc = "TX FIFO write and read offset address"]
pub mod mem_tx_status;
#[doc = "RX FIFO write and read offset address\n\nRead-only, reset value `0x0001_0080`. Fields: [`R`](mem_rx_status::R)."]
pub type MEM_RX_STATUS = crate::Reg<mem_rx_status::MEM_RX_STATUS_SPEC>;
#[doc = "RX FIFO write and read offset address"]
pub mod mem_rx_status;
#[doc = "LP UART transmit and receive status\n\nRead-only, reset value `0`. Fields: [`R`](fsm_status::R)."]
pub type FSM_STATUS = crate::Reg<fsm_status::FSM_STATUS_SPEC>;
#[doc = "LP UART transmit and receive status"]
pub mod fsm_status;
#[doc = "LP UART core clock configuration\n\nRead-write, reset value `0x0300_0000`. Fields: [`R`](clk_conf::R), [`W`](clk_conf::W)."]
pub type CLK_CONF = crate::Reg<clk_conf::CLK_CONF_SPEC>;
#[doc = "LP UART core clock configuration"]
pub mod clk_conf;
#[doc = "LP UART version register\n\nRead-write, reset value `0x0231_2220`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "LP UART version register"]
pub mod date;
#[doc = "LP UART asynchronous FIFO Status\n\nRead-only, reset value `0x0a`. Fields: [`R`](afifo_status::R)."]
pub type AFIFO_STATUS = crate::Reg<afifo_status::AFIFO_STATUS_SPEC>;
#[doc = "LP UART asynchronous FIFO Status"]
pub mod afifo_status;
#[doc = "LP UART register configuration update register\n\nRead-write, reset value `0`. Fields: [`R`](reg_update::R), [`W`](reg_update::W)."]
pub type REG_UPDATE = crate::Reg<reg_update::REG_UPDATE_SPEC>;
#[doc = "LP UART register configuration update register"]
pub mod reg_update;
#[doc = "LP UART ID register\n\nRead-write, reset value `0x0500`. Fields: [`R`](id::R), [`W`](id::W)."]
pub type ID = crate::Reg<id::ID_SPEC>;
#[doc = "LP UART ID register"]
pub mod id;
