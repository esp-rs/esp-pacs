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
    #[doc = "0x00 - GMAC IO MUX configuration register for GMAC_RMII_CLK"]
    #[inline(always)]
    pub const fn gmac_rmii_clk(self) -> GMAC_RMII_CLK {
        unsafe { <GMAC_RMII_CLK>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - GMAC IO MUX configuration register for GMAC_RX_CLK"]
    #[inline(always)]
    pub const fn gmac_rx_clk(self) -> GMAC_RX_CLK {
        unsafe { <GMAC_RX_CLK>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - GMAC IO MUX configuration register for GMAC_PHY_RXDV"]
    #[inline(always)]
    pub const fn gmac_phy_rxdv(self) -> GMAC_PHY_RXDV {
        unsafe { <GMAC_PHY_RXDV>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - GMAC IO MUX configuration register for GMAC_PHY_RXD3"]
    #[inline(always)]
    pub const fn gmac_phy_rxd3(self) -> GMAC_PHY_RXD3 {
        unsafe { <GMAC_PHY_RXD3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - GMAC IO MUX configuration register for GMAC_PHY_RXD2"]
    #[inline(always)]
    pub const fn gmac_phy_rxd2(self) -> GMAC_PHY_RXD2 {
        unsafe { <GMAC_PHY_RXD2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - GMAC IO MUX configuration register for GMAC_PHY_RXD1"]
    #[inline(always)]
    pub const fn gmac_phy_rxd1(self) -> GMAC_PHY_RXD1 {
        unsafe { <GMAC_PHY_RXD1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - GMAC IO MUX configuration register for GMAC_PHY_RXD0"]
    #[inline(always)]
    pub const fn gmac_phy_rxd0(self) -> GMAC_PHY_RXD0 {
        unsafe { <GMAC_PHY_RXD0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SDIO IO MUX configuration register for SDIO_DATA0"]
    #[inline(always)]
    pub const fn sdio_data0(self) -> SDIO_DATA0 {
        unsafe { <SDIO_DATA0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SDIO IO MUX configuration register for SDIO_DATA1"]
    #[inline(always)]
    pub const fn sdio_data1(self) -> SDIO_DATA1 {
        unsafe { <SDIO_DATA1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SDIO IO MUX configuration register for SDIO_DATA2"]
    #[inline(always)]
    pub const fn sdio_data2(self) -> SDIO_DATA2 {
        unsafe { <SDIO_DATA2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - SDIO IO MUX configuration register for SDIO_DATA3"]
    #[inline(always)]
    pub const fn sdio_data3(self) -> SDIO_DATA3 {
        unsafe { <SDIO_DATA3>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SDIO IO MUX configuration register for SDIO_CLK"]
    #[inline(always)]
    pub const fn sdio_clk(self) -> SDIO_CLK {
        unsafe { <SDIO_CLK>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - SDIO IO MUX configuration register for SDIO_CMD"]
    #[inline(always)]
    pub const fn sdio_cmd(self) -> SDIO_CMD {
        unsafe { <SDIO_CMD>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x3f4 - SDIO IO MUX configuration register for ctrl sel"]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - CNNT_IO_MUX clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "GMAC IO MUX configuration register for GMAC_RMII_CLK\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_rmii_clk::R), [`W`](gmac_rmii_clk::W)."]
pub type GMAC_RMII_CLK = crate::Reg<gmac_rmii_clk::GMAC_RMII_CLK_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_RMII_CLK"]
pub mod gmac_rmii_clk;
#[doc = "GMAC IO MUX configuration register for GMAC_RX_CLK\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_rx_clk::R), [`W`](gmac_rx_clk::W)."]
pub type GMAC_RX_CLK = crate::Reg<gmac_rx_clk::GMAC_RX_CLK_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_RX_CLK"]
pub mod gmac_rx_clk;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXDV\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_phy_rxdv::R), [`W`](gmac_phy_rxdv::W)."]
pub type GMAC_PHY_RXDV = crate::Reg<gmac_phy_rxdv::GMAC_PHY_RXDV_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXDV"]
pub mod gmac_phy_rxdv;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD3\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_phy_rxd3::R), [`W`](gmac_phy_rxd3::W)."]
pub type GMAC_PHY_RXD3 = crate::Reg<gmac_phy_rxd3::GMAC_PHY_RXD3_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD3"]
pub mod gmac_phy_rxd3;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD2\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_phy_rxd2::R), [`W`](gmac_phy_rxd2::W)."]
pub type GMAC_PHY_RXD2 = crate::Reg<gmac_phy_rxd2::GMAC_PHY_RXD2_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD2"]
pub mod gmac_phy_rxd2;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD1\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_phy_rxd1::R), [`W`](gmac_phy_rxd1::W)."]
pub type GMAC_PHY_RXD1 = crate::Reg<gmac_phy_rxd1::GMAC_PHY_RXD1_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD1"]
pub mod gmac_phy_rxd1;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD0\n\nRead-write, reset value `0x0528`. Fields: [`R`](gmac_phy_rxd0::R), [`W`](gmac_phy_rxd0::W)."]
pub type GMAC_PHY_RXD0 = crate::Reg<gmac_phy_rxd0::GMAC_PHY_RXD0_SPEC>;
#[doc = "GMAC IO MUX configuration register for GMAC_PHY_RXD0"]
pub mod gmac_phy_rxd0;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA0\n\nRead-write, reset value `0x05ac`. Fields: [`R`](sdio_data0::R), [`W`](sdio_data0::W)."]
pub type SDIO_DATA0 = crate::Reg<sdio_data0::SDIO_DATA0_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA0"]
pub mod sdio_data0;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA1\n\nRead-write, reset value `0x05ac`. Fields: [`R`](sdio_data1::R), [`W`](sdio_data1::W)."]
pub type SDIO_DATA1 = crate::Reg<sdio_data1::SDIO_DATA1_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA1"]
pub mod sdio_data1;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA2\n\nRead-write, reset value `0x05ac`. Fields: [`R`](sdio_data2::R), [`W`](sdio_data2::W)."]
pub type SDIO_DATA2 = crate::Reg<sdio_data2::SDIO_DATA2_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA2"]
pub mod sdio_data2;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA3\n\nRead-write, reset value `0x05ac`. Fields: [`R`](sdio_data3::R), [`W`](sdio_data3::W)."]
pub type SDIO_DATA3 = crate::Reg<sdio_data3::SDIO_DATA3_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_DATA3"]
pub mod sdio_data3;
#[doc = "SDIO IO MUX configuration register for SDIO_CLK\n\nRead-write, reset value `0x0528`. Fields: [`R`](sdio_clk::R), [`W`](sdio_clk::W)."]
pub type SDIO_CLK = crate::Reg<sdio_clk::SDIO_CLK_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_CLK"]
pub mod sdio_clk;
#[doc = "SDIO IO MUX configuration register for SDIO_CMD\n\nRead-write, reset value `0x05ac`. Fields: [`R`](sdio_cmd::R), [`W`](sdio_cmd::W)."]
pub type SDIO_CMD = crate::Reg<sdio_cmd::SDIO_CMD_SPEC>;
#[doc = "SDIO IO MUX configuration register for SDIO_CMD"]
pub mod sdio_cmd;
#[doc = "SDIO IO MUX configuration register for ctrl sel\n\nRead-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SDIO IO MUX configuration register for ctrl sel"]
pub mod ctrl;
#[doc = "CNNT_IO_MUX clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "CNNT_IO_MUX clock gate register"]
pub mod clock_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0250_9120`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
