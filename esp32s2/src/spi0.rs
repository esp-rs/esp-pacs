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
    #[doc = "0x00 - SPI Memory Command Register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SPI Memory Address Register"]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SPI Memory Control Register"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI Memory Control1 Register"]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI Memory Control2 Register"]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI Memory Clock Register"]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SPI Memory User Register"]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SPI Memory User1 Register"]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SPI Memory User2 Register"]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SPI Memory MOSI Data Length Register"]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - SPI Memory MISO Data Length Register"]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SPI Memory Read Status Register"]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SPI Memory External Address Register"]
    #[inline(always)]
    pub const fn ext_addr(self) -> EXT_ADDR {
        unsafe { <EXT_ADDR>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - SPI Memory Miscellaneous Register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - SPI Memory Transmit CRC Register"]
    #[inline(always)]
    pub const fn tx_crc(self) -> TX_CRC {
        unsafe { <TX_CRC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SPI Memory Cache Flash Control Register"]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - SPI Memory Cache SCTRL Register"]
    #[inline(always)]
    pub const fn cache_sctrl(self) -> CACHE_SCTRL {
        unsafe { <CACHE_SCTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - SPI Memory SRAM Command Register"]
    #[inline(always)]
    pub const fn sram_cmd(self) -> SRAM_CMD {
        unsafe { <SRAM_CMD>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - SPI Memory SRAM Read Command Register"]
    #[inline(always)]
    pub const fn sram_drd_cmd(self) -> SRAM_DRD_CMD {
        unsafe { <SRAM_DRD_CMD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - SPI Memory SRAM Write Command Register"]
    #[inline(always)]
    pub const fn sram_dwr_cmd(self) -> SRAM_DWR_CMD {
        unsafe { <SRAM_DWR_CMD>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - SPI Memory SRAM Clock Register"]
    #[inline(always)]
    pub const fn sram_clk(self) -> SRAM_CLK {
        unsafe { <SRAM_CLK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - SPI Memory FSM Register"]
    #[inline(always)]
    pub const fn fsm(self) -> FSM {
        unsafe { <FSM>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x98 - "]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 16) }
    }
    #[doc = "0x98 - SPI Memory Flash Wait Idle Control Register"]
    #[inline(always)]
    pub const fn flash_waiti_ctrl(self) -> FLASH_WAITI_CTRL {
        unsafe { <FLASH_WAITI_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - SPI Memory Flash Suspend Command Register"]
    #[inline(always)]
    pub const fn flash_sus_cmd(self) -> FLASH_SUS_CMD {
        unsafe { <FLASH_SUS_CMD>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - SPI Memory Flash Suspend Control Register"]
    #[inline(always)]
    pub const fn flash_sus_ctrl(self) -> FLASH_SUS_CTRL {
        unsafe { <FLASH_SUS_CTRL>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - SPI Memory Suspend Status Register"]
    #[inline(always)]
    pub const fn sus_status(self) -> SUS_STATUS {
        unsafe { <SUS_STATUS>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - SPI Memory Timing Calibration Register"]
    #[inline(always)]
    pub const fn timing_cali(self) -> TIMING_CALI {
        unsafe { <TIMING_CALI>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - SPI Memory Data In Mode Register"]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - SPI Memory Data In Number Register"]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - SPI Memory Data Out Mode Register"]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - SPI Memory Data Out Number Register"]
    #[inline(always)]
    pub const fn dout_num(self) -> DOUT_NUM {
        unsafe { <DOUT_NUM>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - SPI Memory SRAM Timing Calibration Register"]
    #[inline(always)]
    pub const fn spi_smem_timing_cali(self) -> SPI_SMEM_TIMING_CALI {
        unsafe { <SPI_SMEM_TIMING_CALI>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - SPI Memory SRAM Data In Mode Register"]
    #[inline(always)]
    pub const fn spi_smem_din_mode(self) -> SPI_SMEM_DIN_MODE {
        unsafe { <SPI_SMEM_DIN_MODE>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SPI Memory SRAM Data In Number Register"]
    #[inline(always)]
    pub const fn spi_smem_din_num(self) -> SPI_SMEM_DIN_NUM {
        unsafe { <SPI_SMEM_DIN_NUM>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - SPI Memory SRAM Data Out Mode Register"]
    #[inline(always)]
    pub const fn spi_smem_dout_mode(self) -> SPI_SMEM_DOUT_MODE {
        unsafe { <SPI_SMEM_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - SPI Memory SRAM Data Out Number Register"]
    #[inline(always)]
    pub const fn spi_smem_dout_num(self) -> SPI_SMEM_DOUT_NUM {
        unsafe { <SPI_SMEM_DOUT_NUM>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - SPI Memory SRAM Access Register"]
    #[inline(always)]
    pub const fn spi_smem_ac(self) -> SPI_SMEM_AC {
        unsafe { <SPI_SMEM_AC>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - SPI Memory DDR Register"]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - SPI Memory SRAM DDR Register"]
    #[inline(always)]
    pub const fn spi_smem_ddr(self) -> SPI_SMEM_DDR {
        unsafe { <SPI_SMEM_DDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - SPI Memory Clock Gate Register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0x3fc - SPI Memory Date Register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "SPI Memory Command Register\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "SPI Memory Command Register"]
pub mod cmd;
#[doc = "SPI Memory Address Register\n\nRead-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = "SPI Memory Address Register"]
pub mod addr;
#[doc = "SPI Memory Control Register\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI Memory Control Register"]
pub mod ctrl;
#[doc = "SPI Memory Control1 Register\n\nRead-write, reset value `0`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "SPI Memory Control1 Register"]
pub mod ctrl1;
#[doc = "SPI Memory Control2 Register\n\nRead-write, reset value `0`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "SPI Memory Control2 Register"]
pub mod ctrl2;
#[doc = "SPI Memory Clock Register\n\nRead-write, reset value `0`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI Memory Clock Register"]
pub mod clock;
#[doc = "SPI Memory User Register\n\nRead-write, reset value `0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI Memory User Register"]
pub mod user;
#[doc = "SPI Memory User1 Register\n\nRead-write, reset value `0`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI Memory User1 Register"]
pub mod user1;
#[doc = "SPI Memory User2 Register\n\nRead-write, reset value `0`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI Memory User2 Register"]
pub mod user2;
#[doc = "SPI Memory MOSI Data Length Register\n\nRead-write, reset value `0`. Fields: [`R`](mosi_dlen::R), [`W`](mosi_dlen::W)."]
pub type MOSI_DLEN = crate::Reg<mosi_dlen::MOSI_DLEN_SPEC>;
#[doc = "SPI Memory MOSI Data Length Register"]
pub mod mosi_dlen;
#[doc = "SPI Memory MISO Data Length Register\n\nRead-write, reset value `0`. Fields: [`R`](miso_dlen::R), [`W`](miso_dlen::W)."]
pub type MISO_DLEN = crate::Reg<miso_dlen::MISO_DLEN_SPEC>;
#[doc = "SPI Memory MISO Data Length Register"]
pub mod miso_dlen;
#[doc = "SPI Memory Read Status Register\n\nRead-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = "SPI Memory Read Status Register"]
pub mod rd_status;
#[doc = "SPI Memory External Address Register\n\nRead-write, reset value `0`. Fields: [`R`](ext_addr::R), [`W`](ext_addr::W)."]
pub type EXT_ADDR = crate::Reg<ext_addr::EXT_ADDR_SPEC>;
#[doc = "SPI Memory External Address Register"]
pub mod ext_addr;
#[doc = "SPI Memory Miscellaneous Register\n\nRead-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI Memory Miscellaneous Register"]
pub mod misc;
#[doc = "SPI Memory Transmit CRC Register\n\nRead-write, reset value `0`. Fields: [`R`](tx_crc::R), [`W`](tx_crc::W)."]
pub type TX_CRC = crate::Reg<tx_crc::TX_CRC_SPEC>;
#[doc = "SPI Memory Transmit CRC Register"]
pub mod tx_crc;
#[doc = "SPI Memory Cache Flash Control Register\n\nRead-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = "SPI Memory Cache Flash Control Register"]
pub mod cache_fctrl;
#[doc = "SPI Memory Cache SCTRL Register\n\nRead-write, reset value `0`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = "SPI Memory Cache SCTRL Register"]
pub mod cache_sctrl;
#[doc = "SPI Memory SRAM Command Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
pub type SRAM_CMD = crate::Reg<sram_cmd::SRAM_CMD_SPEC>;
#[doc = "SPI Memory SRAM Command Register"]
pub mod sram_cmd;
#[doc = "SPI Memory SRAM Read Command Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_drd_cmd::R), [`W`](sram_drd_cmd::W)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = "SPI Memory SRAM Read Command Register"]
pub mod sram_drd_cmd;
#[doc = "SPI Memory SRAM Write Command Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_dwr_cmd::R), [`W`](sram_dwr_cmd::W)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = "SPI Memory SRAM Write Command Register"]
pub mod sram_dwr_cmd;
#[doc = "SPI Memory SRAM Clock Register\n\nRead-write, reset value `0`. Fields: [`R`](sram_clk::R), [`W`](sram_clk::W)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = "SPI Memory SRAM Clock Register"]
pub mod sram_clk;
#[doc = "SPI Memory FSM Register\n\nRead-only, reset value `0`. Fields: [`R`](fsm::R)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "SPI Memory FSM Register"]
pub mod fsm;
#[doc = "Read-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = ""]
pub mod w;
#[doc = "SPI Memory Flash Wait Idle Control Register\n\nRead-write, reset value `0`. Fields: [`R`](flash_waiti_ctrl::R), [`W`](flash_waiti_ctrl::W)."]
pub type FLASH_WAITI_CTRL = crate::Reg<flash_waiti_ctrl::FLASH_WAITI_CTRL_SPEC>;
#[doc = "SPI Memory Flash Wait Idle Control Register"]
pub mod flash_waiti_ctrl;
#[doc = "SPI Memory Flash Suspend Command Register\n\nRead-write, reset value `0`. Fields: [`R`](flash_sus_cmd::R), [`W`](flash_sus_cmd::W)."]
pub type FLASH_SUS_CMD = crate::Reg<flash_sus_cmd::FLASH_SUS_CMD_SPEC>;
#[doc = "SPI Memory Flash Suspend Command Register"]
pub mod flash_sus_cmd;
#[doc = "SPI Memory Flash Suspend Control Register\n\nRead-write, reset value `0`. Fields: [`R`](flash_sus_ctrl::R), [`W`](flash_sus_ctrl::W)."]
pub type FLASH_SUS_CTRL = crate::Reg<flash_sus_ctrl::FLASH_SUS_CTRL_SPEC>;
#[doc = "SPI Memory Flash Suspend Control Register"]
pub mod flash_sus_ctrl;
#[doc = "SPI Memory Suspend Status Register\n\nRead-only, reset value `0`. Fields: [`R`](sus_status::R)."]
pub type SUS_STATUS = crate::Reg<sus_status::SUS_STATUS_SPEC>;
#[doc = "SPI Memory Suspend Status Register"]
pub mod sus_status;
#[doc = "SPI Memory Timing Calibration Register\n\nRead-write, reset value `0`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = "SPI Memory Timing Calibration Register"]
pub mod timing_cali;
#[doc = "SPI Memory Data In Mode Register\n\nRead-write, reset value `0`. Fields: [`R`](din_mode::R), [`W`](din_mode::W)."]
pub type DIN_MODE = crate::Reg<din_mode::DIN_MODE_SPEC>;
#[doc = "SPI Memory Data In Mode Register"]
pub mod din_mode;
#[doc = "SPI Memory Data In Number Register\n\nRead-write, reset value `0`. Fields: [`R`](din_num::R), [`W`](din_num::W)."]
pub type DIN_NUM = crate::Reg<din_num::DIN_NUM_SPEC>;
#[doc = "SPI Memory Data In Number Register"]
pub mod din_num;
#[doc = "SPI Memory Data Out Mode Register\n\nRead-write, reset value `0`. Fields: [`R`](dout_mode::R), [`W`](dout_mode::W)."]
pub type DOUT_MODE = crate::Reg<dout_mode::DOUT_MODE_SPEC>;
#[doc = "SPI Memory Data Out Mode Register"]
pub mod dout_mode;
#[doc = "SPI Memory Data Out Number Register\n\nRead-write, reset value `0`. Fields: [`R`](dout_num::R), [`W`](dout_num::W)."]
pub type DOUT_NUM = crate::Reg<dout_num::DOUT_NUM_SPEC>;
#[doc = "SPI Memory Data Out Number Register"]
pub mod dout_num;
#[doc = "SPI Memory SRAM Timing Calibration Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_timing_cali::R), [`W`](spi_smem_timing_cali::W)."]
pub type SPI_SMEM_TIMING_CALI = crate::Reg<spi_smem_timing_cali::SPI_SMEM_TIMING_CALI_SPEC>;
#[doc = "SPI Memory SRAM Timing Calibration Register"]
pub mod spi_smem_timing_cali;
#[doc = "SPI Memory SRAM Data In Mode Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_mode::R), [`W`](spi_smem_din_mode::W)."]
pub type SPI_SMEM_DIN_MODE = crate::Reg<spi_smem_din_mode::SPI_SMEM_DIN_MODE_SPEC>;
#[doc = "SPI Memory SRAM Data In Mode Register"]
pub mod spi_smem_din_mode;
#[doc = "SPI Memory SRAM Data In Number Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_num::R), [`W`](spi_smem_din_num::W)."]
pub type SPI_SMEM_DIN_NUM = crate::Reg<spi_smem_din_num::SPI_SMEM_DIN_NUM_SPEC>;
#[doc = "SPI Memory SRAM Data In Number Register"]
pub mod spi_smem_din_num;
#[doc = "SPI Memory SRAM Data Out Mode Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_dout_mode::R), [`W`](spi_smem_dout_mode::W)."]
pub type SPI_SMEM_DOUT_MODE = crate::Reg<spi_smem_dout_mode::SPI_SMEM_DOUT_MODE_SPEC>;
#[doc = "SPI Memory SRAM Data Out Mode Register"]
pub mod spi_smem_dout_mode;
#[doc = "SPI Memory SRAM Data Out Number Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_dout_num::R), [`W`](spi_smem_dout_num::W)."]
pub type SPI_SMEM_DOUT_NUM = crate::Reg<spi_smem_dout_num::SPI_SMEM_DOUT_NUM_SPEC>;
#[doc = "SPI Memory SRAM Data Out Number Register"]
pub mod spi_smem_dout_num;
#[doc = "SPI Memory SRAM Access Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_ac::R), [`W`](spi_smem_ac::W)."]
pub type SPI_SMEM_AC = crate::Reg<spi_smem_ac::SPI_SMEM_AC_SPEC>;
#[doc = "SPI Memory SRAM Access Register"]
pub mod spi_smem_ac;
#[doc = "SPI Memory DDR Register\n\nRead-write, reset value `0`. Fields: [`R`](ddr::R), [`W`](ddr::W)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = "SPI Memory DDR Register"]
pub mod ddr;
#[doc = "SPI Memory SRAM DDR Register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_ddr::R), [`W`](spi_smem_ddr::W)."]
pub type SPI_SMEM_DDR = crate::Reg<spi_smem_ddr::SPI_SMEM_DDR_SPEC>;
#[doc = "SPI Memory SRAM DDR Register"]
pub mod spi_smem_ddr;
#[doc = "SPI Memory Clock Gate Register\n\nRead-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SPI Memory Clock Gate Register"]
pub mod clock_gate;
pub use crate::aes::{date, DATE};
