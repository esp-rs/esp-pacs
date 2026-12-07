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
    #[doc = "0x08 - SPI0 control register."]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI0 control 1 register."]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI0 control 2 register."]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI_CLK clock division register when SPI0 accesses to flash."]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SPI0 user register."]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SPI0 user1 register."]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SPI0 user2 register."]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x2c - SPI0 read control register."]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SPI0 extended address register."]
    #[inline(always)]
    pub const fn ext_addr(self) -> EXT_ADDR {
        unsafe { <EXT_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SPI0 misc register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3c - SPI0 external RAM bit mode control register."]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - SPI0 external RAM control register"]
    #[inline(always)]
    pub const fn cache_sctrl(self) -> CACHE_SCTRL {
        unsafe { <CACHE_SCTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SPI0 external RAM mode control register"]
    #[inline(always)]
    pub const fn sram_cmd(self) -> SRAM_CMD {
        unsafe { <SRAM_CMD>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - SPI0 external RAM DDR read command control register"]
    #[inline(always)]
    pub const fn sram_drd_cmd(self) -> SRAM_DRD_CMD {
        unsafe { <SRAM_DRD_CMD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - SPI0 external RAM DDR write command control register"]
    #[inline(always)]
    pub const fn sram_dwr_cmd(self) -> SRAM_DWR_CMD {
        unsafe { <SRAM_DWR_CMD>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - SPI_CLK clock division register when SPI0 accesses to Ext_RAM."]
    #[inline(always)]
    pub const fn sram_clk(self) -> SRAM_CLK {
        unsafe { <SRAM_CLK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - SPI0 state machine(FSM) status register."]
    #[inline(always)]
    pub const fn fsm(self) -> FSM {
        unsafe { <FSM>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0xa8 - SPI0 timing compensation register when accesses to flash."]
    #[inline(always)]
    pub const fn timing_cali(self) -> TIMING_CALI {
        unsafe { <TIMING_CALI>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - MSPI input timing delay mode control register when accesses to flash."]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - MSPI input timing delay number control register when accesses to flash."]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - MSPI output timing delay mode control register when accesses to flash."]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xbc - SPI0 Ext_RAM timing compensation register."]
    #[inline(always)]
    pub const fn spi_smem_timing_cali(self) -> SPI_SMEM_TIMING_CALI {
        unsafe { <SPI_SMEM_TIMING_CALI>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - MSPI input timing delay mode control register when accesses to Ext_RAM."]
    #[inline(always)]
    pub const fn spi_smem_din_mode(self) -> SPI_SMEM_DIN_MODE {
        unsafe { <SPI_SMEM_DIN_MODE>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - MSPI input timing delay number control register when accesses to Ext_RAM."]
    #[inline(always)]
    pub const fn spi_smem_din_num(self) -> SPI_SMEM_DIN_NUM {
        unsafe { <SPI_SMEM_DIN_NUM>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - MSPI output timing delay mode control register when accesses to Ext_RAM."]
    #[inline(always)]
    pub const fn spi_smem_dout_mode(self) -> SPI_SMEM_DOUT_MODE {
        unsafe { <SPI_SMEM_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - MSPI ECC control register"]
    #[inline(always)]
    pub const fn ecc_ctrl(self) -> ECC_CTRL {
        unsafe { <ECC_CTRL>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - MSPI ECC error address register"]
    #[inline(always)]
    pub const fn ecc_err_addr(self) -> ECC_ERR_ADDR {
        unsafe { <ECC_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - MSPI ECC error bits register"]
    #[inline(always)]
    pub const fn ecc_err_bit(self) -> ECC_ERR_BIT {
        unsafe { <ECC_ERR_BIT>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xdc - MSPI external RAM ECC and SPI CS timing control register"]
    #[inline(always)]
    pub const fn spi_smem_ac(self) -> SPI_SMEM_AC {
        unsafe { <SPI_SMEM_AC>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - SPI0 flash DDR mode control register"]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - SPI0 external RAM DDR mode control register"]
    #[inline(always)]
    pub const fn spi_smem_ddr(self) -> SPI_SMEM_DDR {
        unsafe { <SPI_SMEM_DDR>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - SPI0 clk_gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - SPI0 module clock select register"]
    #[inline(always)]
    pub const fn core_clk_sel(self) -> CORE_CLK_SEL {
        unsafe { <CORE_CLK_SEL>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - SPI1 interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - SPI1 interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - SPI1 interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - SPI1 interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x3fc - SPI0 version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "SPI0 control register.\n\nRead-write, reset value `0x002c_2000`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI0 control register."]
pub mod ctrl;
#[doc = "SPI0 control 1 register.\n\nRead-write, reset value `0`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "SPI0 control 1 register."]
pub mod ctrl1;
#[doc = "SPI0 control 2 register.\n\nRead-write, reset value `0x2c21`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "SPI0 control 2 register."]
pub mod ctrl2;
#[doc = "SPI_CLK clock division register when SPI0 accesses to flash.\n\nRead-write, reset value `0x0003_0103`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI_CLK clock division register when SPI0 accesses to flash."]
pub mod clock;
#[doc = "SPI0 user register.\n\nRead-write, reset value `0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI0 user register."]
pub mod user;
#[doc = "SPI0 user1 register.\n\nRead-write, reset value `0x5c00_0007`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI0 user1 register."]
pub mod user1;
#[doc = "SPI0 user2 register.\n\nRead-write, reset value `0x7000_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI0 user2 register."]
pub mod user2;
#[doc = "SPI0 read control register.\n\nRead-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = "SPI0 read control register."]
pub mod rd_status;
#[doc = "SPI0 extended address register.\n\nRead-write, reset value `0`. Fields: [`R`](ext_addr::R), [`W`](ext_addr::W)."]
pub type EXT_ADDR = crate::Reg<ext_addr::EXT_ADDR_SPEC>;
#[doc = "SPI0 extended address register."]
pub mod ext_addr;
#[doc = "SPI0 misc register\n\nRead-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI0 misc register"]
pub mod misc;
#[doc = "SPI0 external RAM bit mode control register.\n\nRead-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = "SPI0 external RAM bit mode control register."]
pub mod cache_fctrl;
#[doc = "SPI0 external RAM control register\n\nRead-write, reset value `0x0055_c070`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = "SPI0 external RAM control register"]
pub mod cache_sctrl;
#[doc = "SPI0 external RAM mode control register\n\nRead-write, reset value `0`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
pub type SRAM_CMD = crate::Reg<sram_cmd::SRAM_CMD_SPEC>;
#[doc = "SPI0 external RAM mode control register"]
pub mod sram_cmd;
#[doc = "SPI0 external RAM DDR read command control register\n\nRead-write, reset value `0`. Fields: [`R`](sram_drd_cmd::R), [`W`](sram_drd_cmd::W)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = "SPI0 external RAM DDR read command control register"]
pub mod sram_drd_cmd;
#[doc = "SPI0 external RAM DDR write command control register\n\nRead-write, reset value `0`. Fields: [`R`](sram_dwr_cmd::R), [`W`](sram_dwr_cmd::W)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = "SPI0 external RAM DDR write command control register"]
pub mod sram_dwr_cmd;
#[doc = "SPI_CLK clock division register when SPI0 accesses to Ext_RAM.\n\nRead-write, reset value `0x0003_0103`. Fields: [`R`](sram_clk::R), [`W`](sram_clk::W)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = "SPI_CLK clock division register when SPI0 accesses to Ext_RAM."]
pub mod sram_clk;
#[doc = "SPI0 state machine(FSM) status register.\n\nRead-only, reset value `0`. Fields: [`R`](fsm::R)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "SPI0 state machine(FSM) status register."]
pub mod fsm;
#[doc = "SPI0 timing compensation register when accesses to flash.\n\nRead-write, reset value `0`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = "SPI0 timing compensation register when accesses to flash."]
pub mod timing_cali;
#[doc = "MSPI input timing delay mode control register when accesses to flash.\n\nRead-write, reset value `0`. Fields: [`R`](din_mode::R), [`W`](din_mode::W)."]
pub type DIN_MODE = crate::Reg<din_mode::DIN_MODE_SPEC>;
#[doc = "MSPI input timing delay mode control register when accesses to flash."]
pub mod din_mode;
#[doc = "MSPI input timing delay number control register when accesses to flash.\n\nRead-write, reset value `0`. Fields: [`R`](din_num::R), [`W`](din_num::W)."]
pub type DIN_NUM = crate::Reg<din_num::DIN_NUM_SPEC>;
#[doc = "MSPI input timing delay number control register when accesses to flash."]
pub mod din_num;
#[doc = "MSPI output timing delay mode control register when accesses to flash.\n\nRead-write, reset value `0`. Fields: [`R`](dout_mode::R), [`W`](dout_mode::W)."]
pub type DOUT_MODE = crate::Reg<dout_mode::DOUT_MODE_SPEC>;
#[doc = "MSPI output timing delay mode control register when accesses to flash."]
pub mod dout_mode;
#[doc = "SPI0 Ext_RAM timing compensation register.\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_timing_cali::R), [`W`](spi_smem_timing_cali::W)."]
pub type SPI_SMEM_TIMING_CALI = crate::Reg<spi_smem_timing_cali::SPI_SMEM_TIMING_CALI_SPEC>;
#[doc = "SPI0 Ext_RAM timing compensation register."]
pub mod spi_smem_timing_cali;
#[doc = "MSPI input timing delay mode control register when accesses to Ext_RAM.\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_mode::R), [`W`](spi_smem_din_mode::W)."]
pub type SPI_SMEM_DIN_MODE = crate::Reg<spi_smem_din_mode::SPI_SMEM_DIN_MODE_SPEC>;
#[doc = "MSPI input timing delay mode control register when accesses to Ext_RAM."]
pub mod spi_smem_din_mode;
#[doc = "MSPI input timing delay number control register when accesses to Ext_RAM.\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_num::R), [`W`](spi_smem_din_num::W)."]
pub type SPI_SMEM_DIN_NUM = crate::Reg<spi_smem_din_num::SPI_SMEM_DIN_NUM_SPEC>;
#[doc = "MSPI input timing delay number control register when accesses to Ext_RAM."]
pub mod spi_smem_din_num;
#[doc = "MSPI output timing delay mode control register when accesses to Ext_RAM.\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_dout_mode::R), [`W`](spi_smem_dout_mode::W)."]
pub type SPI_SMEM_DOUT_MODE = crate::Reg<spi_smem_dout_mode::SPI_SMEM_DOUT_MODE_SPEC>;
#[doc = "MSPI output timing delay mode control register when accesses to Ext_RAM."]
pub mod spi_smem_dout_mode;
#[doc = "MSPI ECC control register\n\nRead-write, reset value `0x0a`. Fields: [`R`](ecc_ctrl::R), [`W`](ecc_ctrl::W)."]
pub type ECC_CTRL = crate::Reg<ecc_ctrl::ECC_CTRL_SPEC>;
#[doc = "MSPI ECC control register"]
pub mod ecc_ctrl;
#[doc = "MSPI ECC error address register\n\nRead-only, reset value `0`. Fields: [`R`](ecc_err_addr::R)."]
pub type ECC_ERR_ADDR = crate::Reg<ecc_err_addr::ECC_ERR_ADDR_SPEC>;
#[doc = "MSPI ECC error address register"]
pub mod ecc_err_addr;
#[doc = "MSPI ECC error bits register\n\nRead-only, reset value `0`. Fields: [`R`](ecc_err_bit::R)."]
pub type ECC_ERR_BIT = crate::Reg<ecc_err_bit::ECC_ERR_BIT_SPEC>;
#[doc = "MSPI ECC error bits register"]
pub mod ecc_err_bit;
#[doc = "MSPI external RAM ECC and SPI CS timing control register\n\nRead-write, reset value `0xb084`. Fields: [`R`](spi_smem_ac::R), [`W`](spi_smem_ac::W)."]
pub type SPI_SMEM_AC = crate::Reg<spi_smem_ac::SPI_SMEM_AC_SPEC>;
#[doc = "MSPI external RAM ECC and SPI CS timing control register"]
pub mod spi_smem_ac;
#[doc = "SPI0 flash DDR mode control register\n\nRead-write, reset value `0x3020`. Fields: [`R`](ddr::R), [`W`](ddr::W)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = "SPI0 flash DDR mode control register"]
pub mod ddr;
#[doc = "SPI0 external RAM DDR mode control register\n\nRead-write, reset value `0x3020`. Fields: [`R`](spi_smem_ddr::R), [`W`](spi_smem_ddr::W)."]
pub type SPI_SMEM_DDR = crate::Reg<spi_smem_ddr::SPI_SMEM_DDR_SPEC>;
#[doc = "SPI0 external RAM DDR mode control register"]
pub mod spi_smem_ddr;
#[doc = "SPI0 clk_gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SPI0 clk_gate register"]
pub mod clock_gate;
#[doc = "SPI0 module clock select register\n\nRead-write, reset value `0`. Fields: [`R`](core_clk_sel::R), [`W`](core_clk_sel::W)."]
pub type CORE_CLK_SEL = crate::Reg<core_clk_sel::CORE_CLK_SEL_SPEC>;
#[doc = "SPI0 module clock select register"]
pub mod core_clk_sel;
#[doc = "SPI1 interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "SPI1 interrupt enable register"]
pub mod int_ena;
#[doc = "SPI1 interrupt clear register\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "SPI1 interrupt clear register"]
pub mod int_clr;
#[doc = "SPI1 interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "SPI1 interrupt raw register"]
pub mod int_raw;
#[doc = "SPI1 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "SPI1 interrupt status register"]
pub mod int_st;
#[doc = "SPI0 version control register\n\nRead-write, reset value `0x0210_1040`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "SPI0 version control register"]
pub mod date;
