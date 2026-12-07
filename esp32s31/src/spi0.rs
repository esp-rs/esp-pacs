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
    #[doc = "0x00 - SPI0 FSM status register"]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn addr(self) -> ADDR {
        unsafe { <ADDR>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - SPI0 control register."]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - SPI0 control1 register."]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - SPI0 control2 register."]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - SPI clock division control register."]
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
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn mosi_dlen(self) -> MOSI_DLEN {
        unsafe { <MOSI_DLEN>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn miso_dlen(self) -> MISO_DLEN {
        unsafe { <MISO_DLEN>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - SPI0 read control register."]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - SPI0 misc register"]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn tx_crc(self) -> TX_CRC {
        unsafe { <TX_CRC>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SPI0 bit mode control register."]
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
    #[doc = "0x50 - SPI0 external RAM clock control register"]
    #[inline(always)]
    pub const fn sram_clk(self) -> SRAM_CLK {
        unsafe { <SRAM_CLK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - SPI0 FSM status register"]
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
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn flash_waiti_ctrl(self) -> FLASH_WAITI_CTRL {
        unsafe { <FLASH_WAITI_CTRL>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn flash_sus_ctrl(self) -> FLASH_SUS_CTRL {
        unsafe { <FLASH_SUS_CTRL>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn flash_sus_cmd(self) -> FLASH_SUS_CMD {
        unsafe { <FLASH_SUS_CMD>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn sus_status(self) -> SUS_STATUS {
        unsafe { <SUS_STATUS>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn flash_waiti_ctrl1(self) -> FLASH_WAITI_CTRL1 {
        unsafe { <FLASH_WAITI_CTRL1>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xc0 - SPI0 interrupt enable register"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - SPI0 interrupt clear register"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - SPI0 interrupt raw register"]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - SPI0 interrupt status register"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd4 - SPI0 flash DDR mode control register"]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - SPI0 external RAM DDR mode control register"]
    #[inline(always)]
    pub const fn spi_smem_ddr(self) -> SPI_SMEM_DDR {
        unsafe { <SPI_SMEM_DDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - MSPI DLL function and debug configuration register"]
    #[inline(always)]
    pub const fn dll_dly_db(self) -> DLL_DLY_DB {
        unsafe { <DLL_DLY_DB>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - MSPI DLL debug status0 register"]
    #[inline(always)]
    pub const fn dll_db_st0(self) -> DLL_DB_ST0 {
        unsafe { <DLL_DB_ST0>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - MSPI DLL debug status1 register"]
    #[inline(always)]
    pub const fn dll_db_st1(self) -> DLL_DB_ST1 {
        unsafe { <DLL_DB_ST1>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0x100..0x110 - SPI1 flash PMS section %s attribute register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_attr(self, n: usize) -> SPI_FMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x110 - SPI1 flash PMS section %s attribute register"]
    #[inline(always)]
    pub fn spi_fmem_pms_attr_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 4) }
    }
    #[doc = "0x110..0x120 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_addr(self, n: usize) -> SPI_FMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(272 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x110..0x120 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub fn spi_fmem_pms_addr_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(272), 4, 4) }
    }
    #[doc = "0x120..0x130 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub const fn spi_fmem_pms_size(self, n: usize) -> SPI_FMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_FMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(288 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x130 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub fn spi_fmem_pms_size_iter(self) -> crate::ArrayIter<SPI_FMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 4, 4) }
    }
    #[doc = "0x130..0x140 - SPI1 external RAM PMS section %s attribute register"]
    #[inline(always)]
    pub const fn spi_smem_pms_attr(self, n: usize) -> SPI_SMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(304 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x130..0x140 - SPI1 external RAM PMS section %s attribute register"]
    #[inline(always)]
    pub fn spi_smem_pms_attr_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(304), 4, 4) }
    }
    #[doc = "0x140..0x150 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub const fn spi_smem_pms_addr(self, n: usize) -> SPI_SMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(320 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x150 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub fn spi_smem_pms_addr_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 4, 4) }
    }
    #[doc = "0x150..0x160 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub const fn spi_smem_pms_size(self, n: usize) -> SPI_SMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SPI_SMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(336 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x160 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub fn spi_smem_pms_size_iter(self) -> crate::ArrayIter<SPI_SMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(336), 4, 4) }
    }
    #[doc = "0x160 - SPI1 access reject register"]
    #[inline(always)]
    pub const fn pms_reject(self) -> PMS_REJECT {
        unsafe { <PMS_REJECT>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - SPI1 access reject addr register"]
    #[inline(always)]
    pub const fn pms_reject_addr(self) -> PMS_REJECT_ADDR {
        unsafe { <PMS_REJECT_ADDR>::from_ptr(self.ptr.wrapping_add(356).cast()) }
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
    #[doc = "0x170 - SPI0 AXI request error address."]
    #[inline(always)]
    pub const fn axi_err_addr(self) -> AXI_ERR_ADDR {
        unsafe { <AXI_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - MSPI ECC control register"]
    #[inline(always)]
    pub const fn spi_smem_ecc_ctrl(self) -> SPI_SMEM_ECC_CTRL {
        unsafe { <SPI_SMEM_ECC_CTRL>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - SPI0 AXI address control register"]
    #[inline(always)]
    pub const fn spi_smem_axi_addr_ctrl(self) -> SPI_SMEM_AXI_ADDR_CTRL {
        unsafe { <SPI_SMEM_AXI_ADDR_CTRL>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - SPI0 AXI error response enable register"]
    #[inline(always)]
    pub const fn axi_err_resp_en(self) -> AXI_ERR_RESP_EN {
        unsafe { <AXI_ERR_RESP_EN>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - SPI0 flash timing calibration register"]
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
    #[doc = "0x1a4 - MSPI 16x external RAM input timing delay mode control register"]
    #[inline(always)]
    pub const fn spi_smem_din_hex_mode(self) -> SPI_SMEM_DIN_HEX_MODE {
        unsafe { <SPI_SMEM_DIN_HEX_MODE>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - MSPI 16x external RAM input timing delay number control register"]
    #[inline(always)]
    pub const fn spi_smem_din_hex_num(self) -> SPI_SMEM_DIN_HEX_NUM {
        unsafe { <SPI_SMEM_DIN_HEX_NUM>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - MSPI 16x external RAM output timing adjustment control register"]
    #[inline(always)]
    pub const fn spi_smem_dout_hex_mode(self) -> SPI_SMEM_DOUT_HEX_MODE {
        unsafe { <SPI_SMEM_DOUT_HEX_MODE>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x200 - SPI0 clock gate register"]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - NAND FLASH control register"]
    #[inline(always)]
    pub const fn nand_flash_en(self) -> NAND_FLASH_EN {
        unsafe { <NAND_FLASH_EN>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_sr_addr0(self) -> NAND_FLASH_SR_ADDR0 {
        unsafe { <NAND_FLASH_SR_ADDR0>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_sr_din0(self) -> NAND_FLASH_SR_DIN0 {
        unsafe { <NAND_FLASH_SR_DIN0>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_cfg_data0(self) -> NAND_FLASH_CFG_DATA0 {
        unsafe { <NAND_FLASH_CFG_DATA0>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_cfg_data1(self) -> NAND_FLASH_CFG_DATA1 {
        unsafe { <NAND_FLASH_CFG_DATA1>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_cfg_data2(self) -> NAND_FLASH_CFG_DATA2 {
        unsafe { <NAND_FLASH_CFG_DATA2>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x240 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut0(self) -> NAND_FLASH_CMD_LUT0 {
        unsafe { <NAND_FLASH_CMD_LUT0>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x280 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq0(self) -> NAND_FLASH_SPI_SEQ0 {
        unsafe { <NAND_FLASH_SPI_SEQ0>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x300 - The base address of the memory that stores plaintext in Manual Encryption"]
    #[inline(always)]
    pub const fn xts_plain_base(self) -> XTS_PLAIN_BASE {
        unsafe { <XTS_PLAIN_BASE>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x340 - Manual Encryption Line-Size register"]
    #[inline(always)]
    pub const fn xts_linesize(self) -> XTS_LINESIZE {
        unsafe { <XTS_LINESIZE>::from_ptr(self.ptr.wrapping_add(832).cast()) }
    }
    #[doc = "0x344 - Manual Encryption destination register"]
    #[inline(always)]
    pub const fn xts_destination(self) -> XTS_DESTINATION {
        unsafe { <XTS_DESTINATION>::from_ptr(self.ptr.wrapping_add(836).cast()) }
    }
    #[doc = "0x348 - Manual Encryption physical address register"]
    #[inline(always)]
    pub const fn xts_physical_address(self) -> XTS_PHYSICAL_ADDRESS {
        unsafe { <XTS_PHYSICAL_ADDRESS>::from_ptr(self.ptr.wrapping_add(840).cast()) }
    }
    #[doc = "0x34c - Manual Encryption physical address register"]
    #[inline(always)]
    pub const fn xts_trigger(self) -> XTS_TRIGGER {
        unsafe { <XTS_TRIGGER>::from_ptr(self.ptr.wrapping_add(844).cast()) }
    }
    #[doc = "0x350 - Manual Encryption physical address register"]
    #[inline(always)]
    pub const fn xts_release(self) -> XTS_RELEASE {
        unsafe { <XTS_RELEASE>::from_ptr(self.ptr.wrapping_add(848).cast()) }
    }
    #[doc = "0x354 - Manual Encryption physical address register"]
    #[inline(always)]
    pub const fn xts_destroy(self) -> XTS_DESTROY {
        unsafe { <XTS_DESTROY>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - Manual Encryption physical address register"]
    #[inline(always)]
    pub const fn xts_state(self) -> XTS_STATE {
        unsafe { <XTS_STATE>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x35c - Manual Encryption version register"]
    #[inline(always)]
    pub const fn xts_date(self) -> XTS_DATE {
        unsafe { <XTS_DATE>::from_ptr(self.ptr.wrapping_add(860).cast()) }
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
    #[doc = "0x388 - SPI memory cryption DPA register"]
    #[inline(always)]
    pub const fn dpa_ctrl(self) -> DPA_CTRL {
        unsafe { <DPA_CTRL>::from_ptr(self.ptr.wrapping_add(904).cast()) }
    }
    #[doc = "0x38c - SPI memory cryption PSEUDO register"]
    #[inline(always)]
    pub const fn xts_pseudo_round_conf(self) -> XTS_PSEUDO_ROUND_CONF {
        unsafe { <XTS_PSEUDO_ROUND_CONF>::from_ptr(self.ptr.wrapping_add(908).cast()) }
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
    #[doc = "0x3fc - SPI0 version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "SPI0 FSM status register\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "SPI0 FSM status register"]
pub mod cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](addr::R), [`W`](addr::W)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = ""]
pub mod addr;
#[doc = "SPI0 control register.\n\nRead-write, reset value `0x802c_200c`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = "SPI0 control register."]
pub mod ctrl;
#[doc = "SPI0 control1 register.\n\nRead-write, reset value `0x28c0_0000`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = "SPI0 control1 register."]
pub mod ctrl1;
#[doc = "SPI0 control2 register.\n\nRead-write, reset value `0x2c21`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = "SPI0 control2 register."]
pub mod ctrl2;
#[doc = "SPI clock division control register.\n\nRead-write, reset value `0x0003_0103`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = "SPI clock division control register."]
pub mod clock;
#[doc = "SPI0 user register.\n\nRead-write, reset value `0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = "SPI0 user register."]
pub mod user;
#[doc = "SPI0 user1 register.\n\nRead-write, reset value `0x5c00_0047`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = "SPI0 user1 register."]
pub mod user1;
#[doc = "SPI0 user2 register.\n\nRead-write, reset value `0x7000_0000`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = "SPI0 user2 register."]
pub mod user2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mosi_dlen::R), [`W`](mosi_dlen::W)."]
pub type MOSI_DLEN = crate::Reg<mosi_dlen::MOSI_DLEN_SPEC>;
#[doc = ""]
pub mod mosi_dlen;
#[doc = "Read-write, reset value `0`. Fields: [`R`](miso_dlen::R), [`W`](miso_dlen::W)."]
pub type MISO_DLEN = crate::Reg<miso_dlen::MISO_DLEN_SPEC>;
#[doc = ""]
pub mod miso_dlen;
#[doc = "SPI0 read control register.\n\nRead-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = "SPI0 read control register."]
pub mod rd_status;
#[doc = "SPI0 misc register\n\nRead-write, reset value `0x70`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI0 misc register"]
pub mod misc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](tx_crc::R), [`W`](tx_crc::W)."]
pub type TX_CRC = crate::Reg<tx_crc::TX_CRC_SPEC>;
#[doc = ""]
pub mod tx_crc;
#[doc = "SPI0 bit mode control register.\n\nRead-write, reset value `0xc000_0000`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = "SPI0 bit mode control register."]
pub mod cache_fctrl;
#[doc = "SPI0 external RAM control register\n\nRead-write, reset value `0x0055_c070`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = "SPI0 external RAM control register"]
pub mod cache_sctrl;
#[doc = "SPI0 external RAM mode control register\n\nRead-write, reset value `0x80c0_0000`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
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
#[doc = "SPI0 external RAM clock control register\n\nRead-write, reset value `0x0003_0103`. Fields: [`R`](sram_clk::R), [`W`](sram_clk::W)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = "SPI0 external RAM clock control register"]
pub mod sram_clk;
#[doc = "SPI0 FSM status register\n\nRead-write, reset value `0x0200`. Fields: [`R`](fsm::R), [`W`](fsm::W)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "SPI0 FSM status register"]
pub mod fsm;
#[doc = "Read-write, reset value `0`. Fields: [`R`](w::R), [`W`](w::W)."]
pub type W = crate::Reg<w::W_SPEC>;
#[doc = ""]
pub mod w;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_waiti_ctrl::R), [`W`](flash_waiti_ctrl::W)."]
pub type FLASH_WAITI_CTRL = crate::Reg<flash_waiti_ctrl::FLASH_WAITI_CTRL_SPEC>;
#[doc = ""]
pub mod flash_waiti_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_sus_ctrl::R), [`W`](flash_sus_ctrl::W)."]
pub type FLASH_SUS_CTRL = crate::Reg<flash_sus_ctrl::FLASH_SUS_CTRL_SPEC>;
#[doc = ""]
pub mod flash_sus_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_sus_cmd::R), [`W`](flash_sus_cmd::W)."]
pub type FLASH_SUS_CMD = crate::Reg<flash_sus_cmd::FLASH_SUS_CMD_SPEC>;
#[doc = ""]
pub mod flash_sus_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sus_status::R), [`W`](sus_status::W)."]
pub type SUS_STATUS = crate::Reg<sus_status::SUS_STATUS_SPEC>;
#[doc = ""]
pub mod sus_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](flash_waiti_ctrl1::R), [`W`](flash_waiti_ctrl1::W)."]
pub type FLASH_WAITI_CTRL1 = crate::Reg<flash_waiti_ctrl1::FLASH_WAITI_CTRL1_SPEC>;
#[doc = ""]
pub mod flash_waiti_ctrl1;
#[doc = "SPI0 interrupt enable register\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "SPI0 interrupt enable register"]
pub mod int_ena;
#[doc = "SPI0 interrupt clear register\n\nRead-write, reset value `0`. Fields: [`R`](int_clr::R), [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "SPI0 interrupt clear register"]
pub mod int_clr;
#[doc = "SPI0 interrupt raw register\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "SPI0 interrupt raw register"]
pub mod int_raw;
#[doc = "SPI0 interrupt status register\n\nRead-write, reset value `0`. Fields: [`R`](int_st::R), [`W`](int_st::W)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "SPI0 interrupt status register"]
pub mod int_st;
#[doc = "SPI0 flash DDR mode control register\n\nRead-write, reset value `0x3020`. Fields: [`R`](ddr::R), [`W`](ddr::W)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = "SPI0 flash DDR mode control register"]
pub mod ddr;
#[doc = "SPI0 external RAM DDR mode control register\n\nRead-write, reset value `0x3020`. Fields: [`R`](spi_smem_ddr::R), [`W`](spi_smem_ddr::W)."]
pub type SPI_SMEM_DDR = crate::Reg<spi_smem_ddr::SPI_SMEM_DDR_SPEC>;
#[doc = "SPI0 external RAM DDR mode control register"]
pub mod spi_smem_ddr;
#[doc = "MSPI DLL function and debug configuration register\n\nRead-write, reset value `0`. Fields: [`R`](dll_dly_db::R), [`W`](dll_dly_db::W)."]
pub type DLL_DLY_DB = crate::Reg<dll_dly_db::DLL_DLY_DB_SPEC>;
#[doc = "MSPI DLL function and debug configuration register"]
pub mod dll_dly_db;
#[doc = "MSPI DLL debug status0 register\n\nRead-only, reset value `0`. Fields: [`R`](dll_db_st0::R)."]
pub type DLL_DB_ST0 = crate::Reg<dll_db_st0::DLL_DB_ST0_SPEC>;
#[doc = "MSPI DLL debug status0 register"]
pub mod dll_db_st0;
#[doc = "MSPI DLL debug status1 register\n\nRead-only, reset value `0`. Fields: [`R`](dll_db_st1::R)."]
pub type DLL_DB_ST1 = crate::Reg<dll_db_st1::DLL_DB_ST1_SPEC>;
#[doc = "MSPI DLL debug status1 register"]
pub mod dll_db_st1;
#[doc = "SPI1 flash PMS section %s attribute register\n\nRead-write, reset value `0x1b`. Fields: [`R`](spi_fmem_pms_attr::R), [`W`](spi_fmem_pms_attr::W)."]
pub type SPI_FMEM_PMS_ATTR = crate::Reg<spi_fmem_pms_attr::SPI_FMEM_PMS_ATTR_SPEC>;
#[doc = "SPI1 flash PMS section %s attribute register"]
pub mod spi_fmem_pms_attr;
#[doc = "SPI1 flash PMS section %s start address register\n\nRead-write, reset value `0`. Fields: [`R`](spi_fmem_pms_addr::R), [`W`](spi_fmem_pms_addr::W)."]
pub type SPI_FMEM_PMS_ADDR = crate::Reg<spi_fmem_pms_addr::SPI_FMEM_PMS_ADDR_SPEC>;
#[doc = "SPI1 flash PMS section %s start address register"]
pub mod spi_fmem_pms_addr;
#[doc = "SPI1 flash PMS section %s start address register\n\nRead-write, reset value `0x1000`. Fields: [`R`](spi_fmem_pms_size::R), [`W`](spi_fmem_pms_size::W)."]
pub type SPI_FMEM_PMS_SIZE = crate::Reg<spi_fmem_pms_size::SPI_FMEM_PMS_SIZE_SPEC>;
#[doc = "SPI1 flash PMS section %s start address register"]
pub mod spi_fmem_pms_size;
#[doc = "SPI1 external RAM PMS section %s attribute register\n\nRead-write, reset value `0x1b`. Fields: [`R`](spi_smem_pms_attr::R), [`W`](spi_smem_pms_attr::W)."]
pub type SPI_SMEM_PMS_ATTR = crate::Reg<spi_smem_pms_attr::SPI_SMEM_PMS_ATTR_SPEC>;
#[doc = "SPI1 external RAM PMS section %s attribute register"]
pub mod spi_smem_pms_attr;
#[doc = "SPI1 external RAM PMS section %s start address register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_pms_addr::R), [`W`](spi_smem_pms_addr::W)."]
pub type SPI_SMEM_PMS_ADDR = crate::Reg<spi_smem_pms_addr::SPI_SMEM_PMS_ADDR_SPEC>;
#[doc = "SPI1 external RAM PMS section %s start address register"]
pub mod spi_smem_pms_addr;
#[doc = "SPI1 external RAM PMS section %s start address register\n\nRead-write, reset value `0x1000`. Fields: [`R`](spi_smem_pms_size::R), [`W`](spi_smem_pms_size::W)."]
pub type SPI_SMEM_PMS_SIZE = crate::Reg<spi_smem_pms_size::SPI_SMEM_PMS_SIZE_SPEC>;
#[doc = "SPI1 external RAM PMS section %s start address register"]
pub mod spi_smem_pms_size;
#[doc = "SPI1 access reject register\n\nRead-write, reset value `0`. Fields: [`R`](pms_reject::R), [`W`](pms_reject::W)."]
pub type PMS_REJECT = crate::Reg<pms_reject::PMS_REJECT_SPEC>;
#[doc = "SPI1 access reject register"]
pub mod pms_reject;
#[doc = "SPI1 access reject addr register\n\nRead-only, reset value `0`. Fields: [`R`](pms_reject_addr::R)."]
pub type PMS_REJECT_ADDR = crate::Reg<pms_reject_addr::PMS_REJECT_ADDR_SPEC>;
#[doc = "SPI1 access reject addr register"]
pub mod pms_reject_addr;
#[doc = "MSPI ECC control register\n\nRead-write, reset value `0x0100_5000`. Fields: [`R`](ecc_ctrl::R), [`W`](ecc_ctrl::W)."]
pub type ECC_CTRL = crate::Reg<ecc_ctrl::ECC_CTRL_SPEC>;
#[doc = "MSPI ECC control register"]
pub mod ecc_ctrl;
#[doc = "MSPI ECC error address register\n\nRead-only, reset value `0`. Fields: [`R`](ecc_err_addr::R)."]
pub type ECC_ERR_ADDR = crate::Reg<ecc_err_addr::ECC_ERR_ADDR_SPEC>;
#[doc = "MSPI ECC error address register"]
pub mod ecc_err_addr;
#[doc = "SPI0 AXI request error address.\n\nRead-only, reset value `0`. Fields: [`R`](axi_err_addr::R)."]
pub type AXI_ERR_ADDR = crate::Reg<axi_err_addr::AXI_ERR_ADDR_SPEC>;
#[doc = "SPI0 AXI request error address."]
pub mod axi_err_addr;
#[doc = "MSPI ECC control register\n\nRead-write, reset value `0x0008_0000`. Fields: [`R`](spi_smem_ecc_ctrl::R), [`W`](spi_smem_ecc_ctrl::W)."]
pub type SPI_SMEM_ECC_CTRL = crate::Reg<spi_smem_ecc_ctrl::SPI_SMEM_ECC_CTRL_SPEC>;
#[doc = "MSPI ECC control register"]
pub mod spi_smem_ecc_ctrl;
#[doc = "SPI0 AXI address control register\n\nRead-only, reset value `0xfc00_0000`. Fields: [`R`](spi_smem_axi_addr_ctrl::R)."]
pub type SPI_SMEM_AXI_ADDR_CTRL = crate::Reg<spi_smem_axi_addr_ctrl::SPI_SMEM_AXI_ADDR_CTRL_SPEC>;
#[doc = "SPI0 AXI address control register"]
pub mod spi_smem_axi_addr_ctrl;
#[doc = "SPI0 AXI error response enable register\n\nRead-write, reset value `0`. Fields: [`R`](axi_err_resp_en::R), [`W`](axi_err_resp_en::W)."]
pub type AXI_ERR_RESP_EN = crate::Reg<axi_err_resp_en::AXI_ERR_RESP_EN_SPEC>;
#[doc = "SPI0 AXI error response enable register"]
pub mod axi_err_resp_en;
#[doc = "SPI0 flash timing calibration register\n\nRead-write, reset value `0x01`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = "SPI0 flash timing calibration register"]
pub mod timing_cali;
#[doc = "MSPI flash input timing delay mode control register\n\nRead-write, reset value `0`. Fields: [`R`](din_mode::R), [`W`](din_mode::W)."]
pub type DIN_MODE = crate::Reg<din_mode::DIN_MODE_SPEC>;
#[doc = "MSPI flash input timing delay mode control register"]
pub mod din_mode;
#[doc = "MSPI flash input timing delay number control register\n\nRead-write, reset value `0`. Fields: [`R`](din_num::R), [`W`](din_num::W)."]
pub type DIN_NUM = crate::Reg<din_num::DIN_NUM_SPEC>;
#[doc = "MSPI flash input timing delay number control register"]
pub mod din_num;
#[doc = "MSPI flash output timing adjustment control register\n\nRead-write, reset value `0`. Fields: [`R`](dout_mode::R), [`W`](dout_mode::W)."]
pub type DOUT_MODE = crate::Reg<dout_mode::DOUT_MODE_SPEC>;
#[doc = "MSPI flash output timing adjustment control register"]
pub mod dout_mode;
#[doc = "MSPI external RAM timing calibration register\n\nRead-write, reset value `0x2a81`. Fields: [`R`](spi_smem_timing_cali::R), [`W`](spi_smem_timing_cali::W)."]
pub type SPI_SMEM_TIMING_CALI = crate::Reg<spi_smem_timing_cali::SPI_SMEM_TIMING_CALI_SPEC>;
#[doc = "MSPI external RAM timing calibration register"]
pub mod spi_smem_timing_cali;
#[doc = "MSPI external RAM input timing delay mode control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_mode::R), [`W`](spi_smem_din_mode::W)."]
pub type SPI_SMEM_DIN_MODE = crate::Reg<spi_smem_din_mode::SPI_SMEM_DIN_MODE_SPEC>;
#[doc = "MSPI external RAM input timing delay mode control register"]
pub mod spi_smem_din_mode;
#[doc = "MSPI external RAM input timing delay number control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_num::R), [`W`](spi_smem_din_num::W)."]
pub type SPI_SMEM_DIN_NUM = crate::Reg<spi_smem_din_num::SPI_SMEM_DIN_NUM_SPEC>;
#[doc = "MSPI external RAM input timing delay number control register"]
pub mod spi_smem_din_num;
#[doc = "MSPI external RAM output timing adjustment control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_dout_mode::R), [`W`](spi_smem_dout_mode::W)."]
pub type SPI_SMEM_DOUT_MODE = crate::Reg<spi_smem_dout_mode::SPI_SMEM_DOUT_MODE_SPEC>;
#[doc = "MSPI external RAM output timing adjustment control register"]
pub mod spi_smem_dout_mode;
#[doc = "MSPI external RAM ECC and SPI CS timing control register\n\nRead-write, reset value `0xb084`. Fields: [`R`](spi_smem_ac::R), [`W`](spi_smem_ac::W)."]
pub type SPI_SMEM_AC = crate::Reg<spi_smem_ac::SPI_SMEM_AC_SPEC>;
#[doc = "MSPI external RAM ECC and SPI CS timing control register"]
pub mod spi_smem_ac;
#[doc = "MSPI 16x external RAM input timing delay mode control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_hex_mode::R), [`W`](spi_smem_din_hex_mode::W)."]
pub type SPI_SMEM_DIN_HEX_MODE = crate::Reg<spi_smem_din_hex_mode::SPI_SMEM_DIN_HEX_MODE_SPEC>;
#[doc = "MSPI 16x external RAM input timing delay mode control register"]
pub mod spi_smem_din_hex_mode;
#[doc = "MSPI 16x external RAM input timing delay number control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_din_hex_num::R), [`W`](spi_smem_din_hex_num::W)."]
pub type SPI_SMEM_DIN_HEX_NUM = crate::Reg<spi_smem_din_hex_num::SPI_SMEM_DIN_HEX_NUM_SPEC>;
#[doc = "MSPI 16x external RAM input timing delay number control register"]
pub mod spi_smem_din_hex_num;
#[doc = "MSPI 16x external RAM output timing adjustment control register\n\nRead-write, reset value `0`. Fields: [`R`](spi_smem_dout_hex_mode::R), [`W`](spi_smem_dout_hex_mode::W)."]
pub type SPI_SMEM_DOUT_HEX_MODE = crate::Reg<spi_smem_dout_hex_mode::SPI_SMEM_DOUT_HEX_MODE_SPEC>;
#[doc = "MSPI 16x external RAM output timing adjustment control register"]
pub mod spi_smem_dout_hex_mode;
#[doc = "SPI0 clock gate register\n\nRead-write, reset value `0x01`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = "SPI0 clock gate register"]
pub mod clock_gate;
#[doc = "NAND FLASH control register\n\nRead-only, reset value `0xfffe`. Fields: [`R`](nand_flash_en::R)."]
pub type NAND_FLASH_EN = crate::Reg<nand_flash_en::NAND_FLASH_EN_SPEC>;
#[doc = "NAND FLASH control register"]
pub mod nand_flash_en;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_sr_addr0::R)."]
pub type NAND_FLASH_SR_ADDR0 = crate::Reg<nand_flash_sr_addr0::NAND_FLASH_SR_ADDR0_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_sr_addr0;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_sr_din0::R)."]
pub type NAND_FLASH_SR_DIN0 = crate::Reg<nand_flash_sr_din0::NAND_FLASH_SR_DIN0_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_sr_din0;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cfg_data0::R)."]
pub type NAND_FLASH_CFG_DATA0 = crate::Reg<nand_flash_cfg_data0::NAND_FLASH_CFG_DATA0_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_cfg_data0;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cfg_data1::R)."]
pub type NAND_FLASH_CFG_DATA1 = crate::Reg<nand_flash_cfg_data1::NAND_FLASH_CFG_DATA1_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_cfg_data1;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cfg_data2::R)."]
pub type NAND_FLASH_CFG_DATA2 = crate::Reg<nand_flash_cfg_data2::NAND_FLASH_CFG_DATA2_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_cfg_data2;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut0::R)."]
pub type NAND_FLASH_CMD_LUT0 = crate::Reg<nand_flash_cmd_lut0::NAND_FLASH_CMD_LUT0_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut0;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq0::R)."]
pub type NAND_FLASH_SPI_SEQ0 = crate::Reg<nand_flash_spi_seq0::NAND_FLASH_SPI_SEQ0_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq0;
#[doc = "The base address of the memory that stores plaintext in Manual Encryption\n\nRead-write, reset value `0`. Fields: [`R`](xts_plain_base::R), [`W`](xts_plain_base::W)."]
pub type XTS_PLAIN_BASE = crate::Reg<xts_plain_base::XTS_PLAIN_BASE_SPEC>;
#[doc = "The base address of the memory that stores plaintext in Manual Encryption"]
pub mod xts_plain_base;
#[doc = "Manual Encryption Line-Size register\n\nRead-write, reset value `0`. Fields: [`R`](xts_linesize::R), [`W`](xts_linesize::W)."]
pub type XTS_LINESIZE = crate::Reg<xts_linesize::XTS_LINESIZE_SPEC>;
#[doc = "Manual Encryption Line-Size register"]
pub mod xts_linesize;
#[doc = "Manual Encryption destination register\n\nRead-write, reset value `0`. Fields: [`R`](xts_destination::R), [`W`](xts_destination::W)."]
pub type XTS_DESTINATION = crate::Reg<xts_destination::XTS_DESTINATION_SPEC>;
#[doc = "Manual Encryption destination register"]
pub mod xts_destination;
#[doc = "Manual Encryption physical address register\n\nRead-write, reset value `0`. Fields: [`R`](xts_physical_address::R), [`W`](xts_physical_address::W)."]
pub type XTS_PHYSICAL_ADDRESS = crate::Reg<xts_physical_address::XTS_PHYSICAL_ADDRESS_SPEC>;
#[doc = "Manual Encryption physical address register"]
pub mod xts_physical_address;
#[doc = "Manual Encryption physical address register\n\nWrite-only, reset value `0`. Fields: [`W`](xts_trigger::W)."]
pub type XTS_TRIGGER = crate::Reg<xts_trigger::XTS_TRIGGER_SPEC>;
#[doc = "Manual Encryption physical address register"]
pub mod xts_trigger;
#[doc = "Manual Encryption physical address register\n\nWrite-only, reset value `0`. Fields: [`W`](xts_release::W)."]
pub type XTS_RELEASE = crate::Reg<xts_release::XTS_RELEASE_SPEC>;
#[doc = "Manual Encryption physical address register"]
pub mod xts_release;
#[doc = "Manual Encryption physical address register\n\nWrite-only, reset value `0`. Fields: [`W`](xts_destroy::W)."]
pub type XTS_DESTROY = crate::Reg<xts_destroy::XTS_DESTROY_SPEC>;
#[doc = "Manual Encryption physical address register"]
pub mod xts_destroy;
#[doc = "Manual Encryption physical address register\n\nRead-only, reset value `0`. Fields: [`R`](xts_state::R)."]
pub type XTS_STATE = crate::Reg<xts_state::XTS_STATE_SPEC>;
#[doc = "Manual Encryption physical address register"]
pub mod xts_state;
#[doc = "Manual Encryption version register\n\nRead-write, reset value `0x2021_0907`. Fields: [`R`](xts_date::R), [`W`](xts_date::W)."]
pub type XTS_DATE = crate::Reg<xts_date::XTS_DATE_SPEC>;
#[doc = "Manual Encryption version register"]
pub mod xts_date;
#[doc = "MSPI-MMU item content register\n\nRead-write, reset value `0`. Fields: [`R`](mmu_item_content::R), [`W`](mmu_item_content::W)."]
pub type MMU_ITEM_CONTENT = crate::Reg<mmu_item_content::MMU_ITEM_CONTENT_SPEC>;
#[doc = "MSPI-MMU item content register"]
pub mod mmu_item_content;
#[doc = "MSPI-MMU item index register\n\nRead-write, reset value `0`. Fields: [`R`](mmu_item_index::R), [`W`](mmu_item_index::W)."]
pub type MMU_ITEM_INDEX = crate::Reg<mmu_item_index::MMU_ITEM_INDEX_SPEC>;
#[doc = "MSPI-MMU item index register"]
pub mod mmu_item_index;
#[doc = "MSPI MMU power control register\n\nRead-write, reset value `0x1320_0000`. Fields: [`R`](mmu_power_ctrl::R), [`W`](mmu_power_ctrl::W)."]
pub type MMU_POWER_CTRL = crate::Reg<mmu_power_ctrl::MMU_POWER_CTRL_SPEC>;
#[doc = "MSPI MMU power control register"]
pub mod mmu_power_ctrl;
#[doc = "SPI memory cryption DPA register\n\nRead-write, reset value `0x2f`. Fields: [`R`](dpa_ctrl::R), [`W`](dpa_ctrl::W)."]
pub type DPA_CTRL = crate::Reg<dpa_ctrl::DPA_CTRL_SPEC>;
#[doc = "SPI memory cryption DPA register"]
pub mod dpa_ctrl;
#[doc = "SPI memory cryption PSEUDO register\n\nRead-write, reset value `0x045c`. Fields: [`R`](xts_pseudo_round_conf::R), [`W`](xts_pseudo_round_conf::W)."]
pub type XTS_PSEUDO_ROUND_CONF = crate::Reg<xts_pseudo_round_conf::XTS_PSEUDO_ROUND_CONF_SPEC>;
#[doc = "SPI memory cryption PSEUDO register"]
pub mod xts_pseudo_round_conf;
#[doc = "MSPI ECO high register\n\nRead-write, reset value `0x037c`. Fields: [`R`](registerrnd_eco_high::R), [`W`](registerrnd_eco_high::W)."]
pub type REGISTERRND_ECO_HIGH = crate::Reg<registerrnd_eco_high::REGISTERRND_ECO_HIGH_SPEC>;
#[doc = "MSPI ECO high register"]
pub mod registerrnd_eco_high;
#[doc = "MSPI ECO low register\n\nRead-write, reset value `0x037c`. Fields: [`R`](registerrnd_eco_low::R), [`W`](registerrnd_eco_low::W)."]
pub type REGISTERRND_ECO_LOW = crate::Reg<registerrnd_eco_low::REGISTERRND_ECO_LOW_SPEC>;
#[doc = "MSPI ECO low register"]
pub mod registerrnd_eco_low;
#[doc = "SPI0 version control register\n\nRead-write, reset value `0x0250_9030`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "SPI0 version control register"]
pub mod date;
