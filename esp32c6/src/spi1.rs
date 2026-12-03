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
    #[doc = "0x00 - SPI1 memory command register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - SPI1 address register"]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SPI1 control register."]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI1 control1 register."]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI1 control2 register."]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI1 clock division control register."]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SPI1 user register."]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - SPI1 user1 register."]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - SPI1 user2 register."]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - SPI1 send data bit length control register."]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - SPI1 receive data bit length control register."]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SPI1 status register."]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - SPI1 misc register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - SPI1 TX CRC data register."]
    #[inline(always)]
    pub const fn tx_crc(self) -> TX_CRC {
        unsafe { <TX_CRC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SPI1 bit mode control register."]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x58..0x98 - SPI1 memory data buffer%s"]
    #[inline(always)]
    pub const fn w(self, n: usize) -> W {
        #[allow(clippy::no_effect)]
        [(); 16][n];
        unsafe { <W>::from_ptr(self.ptr.wrapping_add(88 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x58..0x98 - SPI1 memory data buffer%s"]
    #[inline(always)]
    pub fn w_iter(self) -> crate::ArrayIter<W> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(88), 4, 16) }
    }
    #[doc = "0x98 - SPI1 wait idle control register"]
    #[inline(always)]
    pub const fn flash_waiti_ctrl(self) -> FLASH_WAITI_CTRL {
        unsafe { <FLASH_WAITI_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - SPI1 flash suspend control register"]
    #[inline(always)]
    pub const fn flash_sus_ctrl(self) -> FLASH_SUS_CTRL {
        unsafe { <FLASH_SUS_CTRL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - SPI1 flash suspend command register"]
    #[inline(always)]
    pub const fn flash_sus_cmd(self) -> FLASH_SUS_CMD {
        unsafe { <FLASH_SUS_CMD>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - SPI1 flash suspend status register"]
    #[inline(always)]
    pub const fn sus_status(self) -> SUS_STATUS {
        unsafe { <SUS_STATUS>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xc0 - SPI1 interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SPI1 interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - SPI1 interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - SPI1 interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd4 - SPI1 DDR control register"]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - MSPI external RAM DDR mode control register"]
    #[inline(always)]
    pub const fn spi_smem_ddr(self) -> SPI_SMEM_DDR {
        unsafe { <SPI_SMEM_DDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0x100..0x110 - MSPI flash ACE section %s attribute register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_attr(self, n: usize) -> SPI_FMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x110 - MSPI flash ACE section %s attribute register"]
    #[inline(always)]
    pub fn spi_fmem_pms_attr_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 4) }
    }
    #[doc = "0x110..0x120 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_addr(self, n: usize) -> SPI_FMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(272 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x110..0x120 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub fn spi_fmem_pms_addr_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(272), 4, 4) }
    }
    #[doc = "0x120..0x130 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_size(self, n: usize) -> SPI_FMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(288 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x130 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub fn spi_fmem_pms_size_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 4, 4) }
    }
    #[doc = "0x130..0x140 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub const fn spi_smem_pms_attr(self, n: usize) -> SPI_SMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(304 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x130..0x140 - SPI1 flash ACE section %s start address register"]
    #[inline(always)]
    pub fn spi_smem_pms_attr_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(304), 4, 4) }
    }
    #[doc = "0x140..0x150 - SPI1 external RAM ACE section %s start address register"]
    #[inline(always)]
    pub const fn spi_smem_pms_addr(self, n: usize) -> SPI_SMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(320 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x150 - SPI1 external RAM ACE section %s start address register"]
    #[inline(always)]
    pub fn spi_smem_pms_addr_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 4, 4) }
    }
    #[doc = "0x150..0x160 - SPI1 external RAM ACE section %s start address register"]
    #[inline(always)]
    pub const fn spi_smem_pms_size(self, n: usize) -> SPI_SMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(336 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x160 - SPI1 external RAM ACE section %s start address register"]
    #[inline(always)]
    pub fn spi_smem_pms_size_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(336), 4, 4) }
    }
    #[doc = "0x164 - SPI1 access reject register"]
    #[inline(always)]
    pub const fn pms_reject(self) -> PMS_REJECT {
        unsafe { <PMS_REJECT>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - MSPI ECC control register"]
    #[inline(always)]
    pub const fn ecc_ctrl(self) -> ECC_CTRL {
        unsafe { <ECC_CTRL>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - MSPI ECC error address register"]
    #[inline(always)]
    pub const fn ecc_err_addr(self) -> ECC_ERR_ADDR {
        unsafe { <ECC_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - MSPI AXI request error address"]
    #[inline(always)]
    pub const fn axi_err_addr(self) -> AXI_ERR_ADDR {
        unsafe { <AXI_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - MSPI ECC control register"]
    #[inline(always)]
    pub const fn spi_smem_ecc_ctrl(self) -> SPI_SMEM_ECC_CTRL {
        unsafe { <SPI_SMEM_ECC_CTRL>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x180 - SPI1 timing control register"]
    #[inline(always)]
    pub const fn timing_cali(self) -> TIMING_CALI {
        unsafe { <TIMING_CALI>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - MSPI flash input timing delay mode control register"]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - MSPI flash input timing delay number control register"]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - MSPI flash output timing adjustment control register"]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - MSPI external RAM timing calibration register"]
    #[inline(always)]
    pub const fn spi_smem_timing_cali(self) -> SPI_SMEM_TIMING_CALI {
        unsafe { <SPI_SMEM_TIMING_CALI>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - MSPI external RAM input timing delay mode control register"]
    #[inline(always)]
    pub const fn spi_smem_din_mode(self) -> SPI_SMEM_DIN_MODE {
        unsafe { <SPI_SMEM_DIN_MODE>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - MSPI external RAM input timing delay number control register"]
    #[inline(always)]
    pub const fn spi_smem_din_num(self) -> SPI_SMEM_DIN_NUM {
        unsafe { <SPI_SMEM_DIN_NUM>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - MSPI external RAM output timing adjustment control register"]
    #[inline(always)]
    pub const fn spi_smem_dout_mode(self) -> SPI_SMEM_DOUT_MODE {
        unsafe { <SPI_SMEM_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - MSPI external RAM ECC and SPI CS timing control register"]
    #[inline(always)]
    pub const fn spi_smem_ac(self) -> SPI_SMEM_AC {
        unsafe { <SPI_SMEM_AC>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x200 - SPI1 clk_gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x37c - MSPI-MMU item content register"]
    #[inline(always)]
    pub const fn mmu_item_content(self) -> MMU_ITEM_CONTENT {
        unsafe { <MMU_ITEM_CONTENT>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - MSPI-MMU item index register"]
    #[inline(always)]
    pub const fn mmu_item_index(self) -> MMU_ITEM_INDEX {
        unsafe { <MMU_ITEM_INDEX>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x384 - MSPI MMU power control register"]
    #[inline(always)]
    pub const fn mmu_power_ctrl(self) -> MMU_POWER_CTRL {
        unsafe { <MMU_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(900).cast()) }
    }
    #[doc = "0x3f0 - MSPI ECO high register"]
    #[inline(always)]
    pub const fn registerrnd_eco_high(self) -> REGISTERRND_ECO_HIGH {
        unsafe { <REGISTERRND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(1008).cast()) }
    }
    #[doc = "0x3f4 - MSPI ECO low register"]
    #[inline(always)]
    pub const fn registerrnd_eco_low(self) -> REGISTERRND_ECO_LOW {
        unsafe { <REGISTERRND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3fc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "SPI1 memory command register\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "SPI1 memory command register"]
pub mod cmd;
#[doc = "SPI1 address register\n\nRead-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = "SPI1 address register"]
pub mod addr;
#[doc = "SPI1 control register.\n\nRead-write, reset value `0x002c_a00c`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI1 control register."]
pub mod ctrl;
#[doc = "SPI1 control1 register.\n\nRead-write, reset value `0x0ffc`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "SPI1 control1 register."]
pub mod ctrl1;
#[doc = "SPI1 control2 register.\n\nWrite-only, reset value `0`. Fields: [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "SPI1 control2 register."]
pub mod ctrl2;
#[doc = "SPI1 clock division control register.\n\nRead-write, reset value `0x0003_0103`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI1 clock division control register."]
pub mod clock;
#[doc = "SPI1 user register.\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI1 user register."]
pub mod user;
#[doc = "SPI1 user1 register.\n\nRead-write, reset value `0x5c00_0007`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI1 user1 register."]
pub mod user1;
#[doc = "SPI1 user2 register.\n\nRead-write, reset value `0x7000_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI1 user2 register."]
pub mod user2;
#[doc = "SPI1 send data bit length control register.\n\nRead-write, reset value `0`. Fields: [`R`](mosi_dlen::R), [`W`](mosi_dlen::W)."]
pub type MOSI_DLEN = crate::Reg<mosi_dlen::MOSI_DLEN_SPEC>;
#[doc = "SPI1 send data bit length control register."]
pub mod mosi_dlen;
#[doc = "SPI1 receive data bit length control register.\n\nRead-write, reset value `0`. Fields: [`R`](miso_dlen::R), [`W`](miso_dlen::W)."]
pub type MISO_DLEN = crate::Reg<miso_dlen::MISO_DLEN_SPEC>;
#[doc = "SPI1 receive data bit length control register."]
pub mod miso_dlen;
#[doc = "SPI1 status register.\n\nRead-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = "SPI1 status register."]
pub mod rd_status;
#[doc = "SPI1 misc register\n\nRead-write, reset value `0x02`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI1 misc register"]
pub mod misc;
#[doc = "SPI1 TX CRC data register.\n\nRead-only, reset value `0xffff_ffff`. Fields: [`R`](tx_crc::R)."]
pub type TX_CRC = crate::Reg<tx_crc::TX_CRC_SPEC>;
#[doc = "SPI1 TX CRC data register."]
pub mod tx_crc;
#[doc = "SPI1 bit mode control register.\n\nRead-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = "SPI1 bit mode control register."]
pub mod cache_fctrl;
#[doc = "SPI1 memory data buffer%s\n\nRead-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = "SPI1 memory data buffer%s"]
pub mod w;
#[doc = "SPI1 wait idle control register\n\nRead-write, reset value `0x0005_0001`. Fields: [`R`](flash_waiti_ctrl::R), [`W`](flash_waiti_ctrl::W)."]
pub type FLASH_WAITI_CTRL = crate::Reg<flash_waiti_ctrl::FLASH_WAITI_CTRL_SPEC>;
#[doc = "SPI1 wait idle control register"]
pub mod flash_waiti_ctrl;
#[doc = "SPI1 flash suspend control register\n\nRead-write, reset value `0x0800_2000`. Fields: [`R`](flash_sus_ctrl::R), [`W`](flash_sus_ctrl::W)."]
pub type FLASH_SUS_CTRL = crate::Reg<flash_sus_ctrl::FLASH_SUS_CTRL_SPEC>;
#[doc = "SPI1 flash suspend control register"]
pub mod flash_sus_ctrl;
#[doc = "SPI1 flash suspend command register\n\nRead-write, reset value `0x0005_7575`. Fields: [`R`](flash_sus_cmd::R), [`W`](flash_sus_cmd::W)."]
pub type FLASH_SUS_CMD = crate::Reg<flash_sus_cmd::FLASH_SUS_CMD_SPEC>;
#[doc = "SPI1 flash suspend command register"]
pub mod flash_sus_cmd;
#[doc = "SPI1 flash suspend status register\n\nRead-write, reset value `0x7a7a_0000`. Fields: [`R`](sus_status::R), [`W`](sus_status::W)."]
pub type SUS_STATUS = crate::Reg<sus_status::SUS_STATUS_SPEC>;
#[doc = "SPI1 flash suspend status register"]
pub mod sus_status;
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
#[doc = "SPI1 DDR control register\n\nRead-only, reset value `0x20`. Fields: [`R`](ddr::R)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = "SPI1 DDR control register"]
pub mod ddr;
#[doc = "SPI1 timing control register\n\nRead-write, reset value `0`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = "SPI1 timing control register"]
pub mod timing_cali;
#[doc = "SPI1 clk_gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SPI1 clk_gate register"]
pub mod clock_gate;
pub use crate::{
    aes::{date, DATE},
    spi0::{
        axi_err_addr,
        din_mode,
        din_num,
        dout_mode,
        ecc_ctrl,
        ecc_err_addr,
        mmu_item_content,
        mmu_item_index,
        mmu_power_ctrl,
        pms_reject,
        registerrnd_eco_high,
        registerrnd_eco_low,
        spi_fmem_pms_addr,
        spi_fmem_pms_attr,
        spi_fmem_pms_size,
        spi_smem_ac,
        spi_smem_ddr,
        spi_smem_din_mode,
        spi_smem_din_num,
        spi_smem_dout_mode,
        spi_smem_ecc_ctrl,
        spi_smem_pms_addr,
        spi_smem_pms_attr,
        spi_smem_pms_size,
        spi_smem_timing_cali,
        AXI_ERR_ADDR,
        DIN_MODE,
        DIN_NUM,
        DOUT_MODE,
        ECC_CTRL,
        ECC_ERR_ADDR,
        MMU_ITEM_CONTENT,
        MMU_ITEM_INDEX,
        MMU_POWER_CTRL,
        PMS_REJECT,
        REGISTERRND_ECO_HIGH,
        REGISTERRND_ECO_LOW,
        SPI_FMEM_PMS_ADDR,
        SPI_FMEM_PMS_ATTR,
        SPI_FMEM_PMS_SIZE,
        SPI_SMEM_AC,
        SPI_SMEM_DDR,
        SPI_SMEM_DIN_MODE,
        SPI_SMEM_DIN_NUM,
        SPI_SMEM_DOUT_MODE,
        SPI_SMEM_ECC_CTRL,
        SPI_SMEM_PMS_ADDR,
        SPI_SMEM_PMS_ATTR,
        SPI_SMEM_PMS_SIZE,
        SPI_SMEM_TIMING_CALI,
    },
};
