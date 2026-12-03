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
    #[doc = "0x04 - SPI0 USR_CMD address register"]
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
    pub const fn smem_ddr(self) -> SMEM_DDR {
        unsafe { <SMEM_DDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0x100 - MSPI flash PMS section $n attribute register"]
    #[inline(always)]
    pub const fn fmem_pms0_attr(self) -> FMEM_PMS0_ATTR {
        unsafe { <FMEM_PMS0_ATTR>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - SPI1 flash PMS section $n attribute register"]
    #[inline(always)]
    pub const fn fmem_pms1_attr(self) -> FMEM_PMS1_ATTR {
        unsafe { <FMEM_PMS1_ATTR>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - SPI1 flash PMS section $n attribute register"]
    #[inline(always)]
    pub const fn fmem_pms2_attr(self) -> FMEM_PMS2_ATTR {
        unsafe { <FMEM_PMS2_ATTR>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - SPI1 flash PMS section $n attribute register"]
    #[inline(always)]
    pub const fn fmem_pms3_attr(self) -> FMEM_PMS3_ATTR {
        unsafe { <FMEM_PMS3_ATTR>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110..0x120 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub const fn fmem_pms_addr(self, n: usize) -> FMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(272 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x110..0x120 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub fn fmem_pms_addr_iter(self) -> crate::ArrayIter<FMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(272), 4, 4) }
    }
    #[doc = "0x120..0x130 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub const fn fmem_pms_size(self, n: usize) -> FMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(288 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x130 - SPI1 flash PMS section %s start address register"]
    #[inline(always)]
    pub fn fmem_pms_size_iter(self) -> crate::ArrayIter<FMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 4, 4) }
    }
    #[doc = "0x130 - SPI1 flash PMS section $n start address register"]
    #[inline(always)]
    pub const fn smem_pms0_attr(self) -> SMEM_PMS0_ATTR {
        unsafe { <SMEM_PMS0_ATTR>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - SPI1 external RAM PMS section $n attribute register"]
    #[inline(always)]
    pub const fn smem_pms1_attr(self) -> SMEM_PMS1_ATTR {
        unsafe { <SMEM_PMS1_ATTR>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - SPI1 external RAM PMS section $n attribute register"]
    #[inline(always)]
    pub const fn smem_pms2_attr(self) -> SMEM_PMS2_ATTR {
        unsafe { <SMEM_PMS2_ATTR>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - SPI1 external RAM PMS section $n attribute register"]
    #[inline(always)]
    pub const fn smem_pms3_attr(self) -> SMEM_PMS3_ATTR {
        unsafe { <SMEM_PMS3_ATTR>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140..0x150 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub const fn smem_pms_addr(self, n: usize) -> SMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(320 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x150 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub fn smem_pms_addr_iter(self) -> crate::ArrayIter<SMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 4, 4) }
    }
    #[doc = "0x150..0x160 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub const fn smem_pms_size(self, n: usize) -> SMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(336 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x160 - SPI1 external RAM PMS section %s start address register"]
    #[inline(always)]
    pub fn smem_pms_size_iter(self) -> crate::ArrayIter<SMEM_PMS_SIZE> {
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
    pub const fn smem_ecc_ctrl(self) -> SMEM_ECC_CTRL {
        unsafe { <SMEM_ECC_CTRL>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - SPI0 AXI address control register"]
    #[inline(always)]
    pub const fn smem_axi_addr_ctrl(self) -> SMEM_AXI_ADDR_CTRL {
        unsafe { <SMEM_AXI_ADDR_CTRL>::from_ptr(self.ptr.wrapping_add(376).cast()) }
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
    pub const fn smem_timing_cali(self) -> SMEM_TIMING_CALI {
        unsafe { <SMEM_TIMING_CALI>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - MSPI external RAM input timing delay mode control register"]
    #[inline(always)]
    pub const fn smem_din_mode(self) -> SMEM_DIN_MODE {
        unsafe { <SMEM_DIN_MODE>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - MSPI external RAM input timing delay number control register"]
    #[inline(always)]
    pub const fn smem_din_num(self) -> SMEM_DIN_NUM {
        unsafe { <SMEM_DIN_NUM>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - MSPI external RAM output timing adjustment control register"]
    #[inline(always)]
    pub const fn smem_dout_mode(self) -> SMEM_DOUT_MODE {
        unsafe { <SMEM_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - MSPI external RAM ECC and SPI CS timing control register"]
    #[inline(always)]
    pub const fn smem_ac(self) -> SMEM_AC {
        unsafe { <SMEM_AC>::from_ptr(self.ptr.wrapping_add(416).cast()) }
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
    #[doc = "0x244 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut1(self) -> NAND_FLASH_CMD_LUT1 {
        unsafe { <NAND_FLASH_CMD_LUT1>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut2(self) -> NAND_FLASH_CMD_LUT2 {
        unsafe { <NAND_FLASH_CMD_LUT2>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut3(self) -> NAND_FLASH_CMD_LUT3 {
        unsafe { <NAND_FLASH_CMD_LUT3>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut4(self) -> NAND_FLASH_CMD_LUT4 {
        unsafe { <NAND_FLASH_CMD_LUT4>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut5(self) -> NAND_FLASH_CMD_LUT5 {
        unsafe { <NAND_FLASH_CMD_LUT5>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut6(self) -> NAND_FLASH_CMD_LUT6 {
        unsafe { <NAND_FLASH_CMD_LUT6>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut7(self) -> NAND_FLASH_CMD_LUT7 {
        unsafe { <NAND_FLASH_CMD_LUT7>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut8(self) -> NAND_FLASH_CMD_LUT8 {
        unsafe { <NAND_FLASH_CMD_LUT8>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut9(self) -> NAND_FLASH_CMD_LUT9 {
        unsafe { <NAND_FLASH_CMD_LUT9>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut10(self) -> NAND_FLASH_CMD_LUT10 {
        unsafe { <NAND_FLASH_CMD_LUT10>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut11(self) -> NAND_FLASH_CMD_LUT11 {
        unsafe { <NAND_FLASH_CMD_LUT11>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut12(self) -> NAND_FLASH_CMD_LUT12 {
        unsafe { <NAND_FLASH_CMD_LUT12>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut13(self) -> NAND_FLASH_CMD_LUT13 {
        unsafe { <NAND_FLASH_CMD_LUT13>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x278 - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut14(self) -> NAND_FLASH_CMD_LUT14 {
        unsafe { <NAND_FLASH_CMD_LUT14>::from_ptr(self.ptr.wrapping_add(632).cast()) }
    }
    #[doc = "0x27c - MSPI NAND FLASH CMD LUT control register"]
    #[inline(always)]
    pub const fn nand_flash_cmd_lut15(self) -> NAND_FLASH_CMD_LUT15 {
        unsafe { <NAND_FLASH_CMD_LUT15>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq0(self) -> NAND_FLASH_SPI_SEQ0 {
        unsafe { <NAND_FLASH_SPI_SEQ0>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq1(self) -> NAND_FLASH_SPI_SEQ1 {
        unsafe { <NAND_FLASH_SPI_SEQ1>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq2(self) -> NAND_FLASH_SPI_SEQ2 {
        unsafe { <NAND_FLASH_SPI_SEQ2>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq3(self) -> NAND_FLASH_SPI_SEQ3 {
        unsafe { <NAND_FLASH_SPI_SEQ3>::from_ptr(self.ptr.wrapping_add(652).cast()) }
    }
    #[doc = "0x290 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq4(self) -> NAND_FLASH_SPI_SEQ4 {
        unsafe { <NAND_FLASH_SPI_SEQ4>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq5(self) -> NAND_FLASH_SPI_SEQ5 {
        unsafe { <NAND_FLASH_SPI_SEQ5>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq6(self) -> NAND_FLASH_SPI_SEQ6 {
        unsafe { <NAND_FLASH_SPI_SEQ6>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x29c - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq7(self) -> NAND_FLASH_SPI_SEQ7 {
        unsafe { <NAND_FLASH_SPI_SEQ7>::from_ptr(self.ptr.wrapping_add(668).cast()) }
    }
    #[doc = "0x2a0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq8(self) -> NAND_FLASH_SPI_SEQ8 {
        unsafe { <NAND_FLASH_SPI_SEQ8>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq9(self) -> NAND_FLASH_SPI_SEQ9 {
        unsafe { <NAND_FLASH_SPI_SEQ9>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq10(self) -> NAND_FLASH_SPI_SEQ10 {
        unsafe { <NAND_FLASH_SPI_SEQ10>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq11(self) -> NAND_FLASH_SPI_SEQ11 {
        unsafe { <NAND_FLASH_SPI_SEQ11>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq12(self) -> NAND_FLASH_SPI_SEQ12 {
        unsafe { <NAND_FLASH_SPI_SEQ12>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq13(self) -> NAND_FLASH_SPI_SEQ13 {
        unsafe { <NAND_FLASH_SPI_SEQ13>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq14(self) -> NAND_FLASH_SPI_SEQ14 {
        unsafe { <NAND_FLASH_SPI_SEQ14>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2bc - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq15(self) -> NAND_FLASH_SPI_SEQ15 {
        unsafe { <NAND_FLASH_SPI_SEQ15>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq16(self) -> NAND_FLASH_SPI_SEQ16 {
        unsafe { <NAND_FLASH_SPI_SEQ16>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq17(self) -> NAND_FLASH_SPI_SEQ17 {
        unsafe { <NAND_FLASH_SPI_SEQ17>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq18(self) -> NAND_FLASH_SPI_SEQ18 {
        unsafe { <NAND_FLASH_SPI_SEQ18>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq19(self) -> NAND_FLASH_SPI_SEQ19 {
        unsafe { <NAND_FLASH_SPI_SEQ19>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq20(self) -> NAND_FLASH_SPI_SEQ20 {
        unsafe { <NAND_FLASH_SPI_SEQ20>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq21(self) -> NAND_FLASH_SPI_SEQ21 {
        unsafe { <NAND_FLASH_SPI_SEQ21>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq22(self) -> NAND_FLASH_SPI_SEQ22 {
        unsafe { <NAND_FLASH_SPI_SEQ22>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq23(self) -> NAND_FLASH_SPI_SEQ23 {
        unsafe { <NAND_FLASH_SPI_SEQ23>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq24(self) -> NAND_FLASH_SPI_SEQ24 {
        unsafe { <NAND_FLASH_SPI_SEQ24>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq25(self) -> NAND_FLASH_SPI_SEQ25 {
        unsafe { <NAND_FLASH_SPI_SEQ25>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq26(self) -> NAND_FLASH_SPI_SEQ26 {
        unsafe { <NAND_FLASH_SPI_SEQ26>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq27(self) -> NAND_FLASH_SPI_SEQ27 {
        unsafe { <NAND_FLASH_SPI_SEQ27>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq28(self) -> NAND_FLASH_SPI_SEQ28 {
        unsafe { <NAND_FLASH_SPI_SEQ28>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq29(self) -> NAND_FLASH_SPI_SEQ29 {
        unsafe { <NAND_FLASH_SPI_SEQ29>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq30(self) -> NAND_FLASH_SPI_SEQ30 {
        unsafe { <NAND_FLASH_SPI_SEQ30>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - NAND FLASH SPI SEQ control register"]
    #[inline(always)]
    pub const fn nand_flash_spi_seq31(self) -> NAND_FLASH_SPI_SEQ31 {
        unsafe { <NAND_FLASH_SPI_SEQ31>::from_ptr(self.ptr.wrapping_add(764).cast()) }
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
#[doc = "SPI0 FSM status register\n\nRead-only, reset value `0`. Fields: [`R`](cmd::R)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "SPI0 FSM status register"]
pub mod cmd;
#[doc = "SPI0 USR_CMD address register\n\nRead-only, reset value `0`. Fields: [`R`](addr::R)."]
pub type ADDR = crate::Reg<addr::ADDR_SPEC>;
#[doc = "SPI0 USR_CMD address register"]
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
#[doc = "SPI0 read control register.\n\nRead-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = "SPI0 read control register."]
pub mod rd_status;
#[doc = "SPI0 misc register\n\nRead-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = "SPI0 misc register"]
pub mod misc;
#[doc = "SPI0 bit mode control register.\n\nRead-write, reset value `0xc000_0000`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = "SPI0 bit mode control register."]
pub mod cache_fctrl;
#[doc = "SPI0 external RAM control register\n\nRead-only, reset value `0x0055_c070`. Fields: [`R`](cache_sctrl::R)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = "SPI0 external RAM control register"]
pub mod cache_sctrl;
#[doc = "SPI0 external RAM mode control register\n\nRead-write, reset value `0xc040_0000`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
pub type SRAM_CMD = crate::Reg<sram_cmd::SRAM_CMD_SPEC>;
#[doc = "SPI0 external RAM mode control register"]
pub mod sram_cmd;
#[doc = "SPI0 external RAM DDR read command control register\n\nRead-only, reset value `0`. Fields: [`R`](sram_drd_cmd::R)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = "SPI0 external RAM DDR read command control register"]
pub mod sram_drd_cmd;
#[doc = "SPI0 external RAM DDR write command control register\n\nRead-only, reset value `0`. Fields: [`R`](sram_dwr_cmd::R)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = "SPI0 external RAM DDR write command control register"]
pub mod sram_dwr_cmd;
#[doc = "SPI0 external RAM clock control register\n\nRead-only, reset value `0x0003_0103`. Fields: [`R`](sram_clk::R)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = "SPI0 external RAM clock control register"]
pub mod sram_clk;
#[doc = "SPI0 FSM status register\n\nRead-write, reset value `0x0200`. Fields: [`R`](fsm::R), [`W`](fsm::W)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = "SPI0 FSM status register"]
pub mod fsm;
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
#[doc = "SPI0 interrupt status register\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "SPI0 interrupt status register"]
pub mod int_st;
#[doc = "SPI0 flash DDR mode control register\n\nRead-only, reset value `0x3020`. Fields: [`R`](ddr::R)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = "SPI0 flash DDR mode control register"]
pub mod ddr;
#[doc = "SPI0 external RAM DDR mode control register\n\nRead-only, reset value `0x3020`. Fields: [`R`](smem_ddr::R)."]
pub type SMEM_DDR = crate::Reg<smem_ddr::SMEM_DDR_SPEC>;
#[doc = "SPI0 external RAM DDR mode control register"]
pub mod smem_ddr;
#[doc = "MSPI flash PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](fmem_pms0_attr::R), [`W`](fmem_pms0_attr::W)."]
pub type FMEM_PMS0_ATTR = crate::Reg<fmem_pms0_attr::FMEM_PMS0_ATTR_SPEC>;
#[doc = "MSPI flash PMS section $n attribute register"]
pub mod fmem_pms0_attr;
#[doc = "SPI1 flash PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](fmem_pms1_attr::R), [`W`](fmem_pms1_attr::W)."]
pub type FMEM_PMS1_ATTR = crate::Reg<fmem_pms1_attr::FMEM_PMS1_ATTR_SPEC>;
#[doc = "SPI1 flash PMS section $n attribute register"]
pub mod fmem_pms1_attr;
#[doc = "SPI1 flash PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](fmem_pms2_attr::R), [`W`](fmem_pms2_attr::W)."]
pub type FMEM_PMS2_ATTR = crate::Reg<fmem_pms2_attr::FMEM_PMS2_ATTR_SPEC>;
#[doc = "SPI1 flash PMS section $n attribute register"]
pub mod fmem_pms2_attr;
#[doc = "SPI1 flash PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](fmem_pms3_attr::R), [`W`](fmem_pms3_attr::W)."]
pub type FMEM_PMS3_ATTR = crate::Reg<fmem_pms3_attr::FMEM_PMS3_ATTR_SPEC>;
#[doc = "SPI1 flash PMS section $n attribute register"]
pub mod fmem_pms3_attr;
#[doc = "SPI1 flash PMS section %s start address register\n\nRead-write, reset value `0`. Fields: [`R`](fmem_pms_addr::R), [`W`](fmem_pms_addr::W)."]
pub type FMEM_PMS_ADDR = crate::Reg<fmem_pms_addr::FMEM_PMS_ADDR_SPEC>;
#[doc = "SPI1 flash PMS section %s start address register"]
pub mod fmem_pms_addr;
#[doc = "SPI1 flash PMS section %s start address register\n\nRead-write, reset value `0x1000`. Fields: [`R`](fmem_pms_size::R), [`W`](fmem_pms_size::W)."]
pub type FMEM_PMS_SIZE = crate::Reg<fmem_pms_size::FMEM_PMS_SIZE_SPEC>;
#[doc = "SPI1 flash PMS section %s start address register"]
pub mod fmem_pms_size;
#[doc = "SPI1 flash PMS section $n start address register\n\nRead-write, reset value `0x03`. Fields: [`R`](smem_pms0_attr::R), [`W`](smem_pms0_attr::W)."]
pub type SMEM_PMS0_ATTR = crate::Reg<smem_pms0_attr::SMEM_PMS0_ATTR_SPEC>;
#[doc = "SPI1 flash PMS section $n start address register"]
pub mod smem_pms0_attr;
#[doc = "SPI1 external RAM PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](smem_pms1_attr::R), [`W`](smem_pms1_attr::W)."]
pub type SMEM_PMS1_ATTR = crate::Reg<smem_pms1_attr::SMEM_PMS1_ATTR_SPEC>;
#[doc = "SPI1 external RAM PMS section $n attribute register"]
pub mod smem_pms1_attr;
#[doc = "SPI1 external RAM PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](smem_pms2_attr::R), [`W`](smem_pms2_attr::W)."]
pub type SMEM_PMS2_ATTR = crate::Reg<smem_pms2_attr::SMEM_PMS2_ATTR_SPEC>;
#[doc = "SPI1 external RAM PMS section $n attribute register"]
pub mod smem_pms2_attr;
#[doc = "SPI1 external RAM PMS section $n attribute register\n\nRead-write, reset value `0x03`. Fields: [`R`](smem_pms3_attr::R), [`W`](smem_pms3_attr::W)."]
pub type SMEM_PMS3_ATTR = crate::Reg<smem_pms3_attr::SMEM_PMS3_ATTR_SPEC>;
#[doc = "SPI1 external RAM PMS section $n attribute register"]
pub mod smem_pms3_attr;
#[doc = "SPI1 external RAM PMS section %s start address register\n\nRead-only, reset value `0`. Fields: [`R`](smem_pms_addr::R)."]
pub type SMEM_PMS_ADDR = crate::Reg<smem_pms_addr::SMEM_PMS_ADDR_SPEC>;
#[doc = "SPI1 external RAM PMS section %s start address register"]
pub mod smem_pms_addr;
#[doc = "SPI1 external RAM PMS section %s start address register\n\nRead-only, reset value `0x1000`. Fields: [`R`](smem_pms_size::R)."]
pub type SMEM_PMS_SIZE = crate::Reg<smem_pms_size::SMEM_PMS_SIZE_SPEC>;
#[doc = "SPI1 external RAM PMS section %s start address register"]
pub mod smem_pms_size;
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
#[doc = "MSPI ECC control register\n\nRead-only, reset value `0x0008_0000`. Fields: [`R`](smem_ecc_ctrl::R)."]
pub type SMEM_ECC_CTRL = crate::Reg<smem_ecc_ctrl::SMEM_ECC_CTRL_SPEC>;
#[doc = "MSPI ECC control register"]
pub mod smem_ecc_ctrl;
#[doc = "SPI0 AXI address control register\n\nRead-only, reset value `0xfc00_0000`. Fields: [`R`](smem_axi_addr_ctrl::R)."]
pub type SMEM_AXI_ADDR_CTRL = crate::Reg<smem_axi_addr_ctrl::SMEM_AXI_ADDR_CTRL_SPEC>;
#[doc = "SPI0 AXI address control register"]
pub mod smem_axi_addr_ctrl;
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
#[doc = "MSPI external RAM timing calibration register\n\nRead-only, reset value `0x0281`. Fields: [`R`](smem_timing_cali::R)."]
pub type SMEM_TIMING_CALI = crate::Reg<smem_timing_cali::SMEM_TIMING_CALI_SPEC>;
#[doc = "MSPI external RAM timing calibration register"]
pub mod smem_timing_cali;
#[doc = "MSPI external RAM input timing delay mode control register\n\nRead-only, reset value `0`. Fields: [`R`](smem_din_mode::R)."]
pub type SMEM_DIN_MODE = crate::Reg<smem_din_mode::SMEM_DIN_MODE_SPEC>;
#[doc = "MSPI external RAM input timing delay mode control register"]
pub mod smem_din_mode;
#[doc = "MSPI external RAM input timing delay number control register\n\nRead-only, reset value `0`. Fields: [`R`](smem_din_num::R)."]
pub type SMEM_DIN_NUM = crate::Reg<smem_din_num::SMEM_DIN_NUM_SPEC>;
#[doc = "MSPI external RAM input timing delay number control register"]
pub mod smem_din_num;
#[doc = "MSPI external RAM output timing adjustment control register\n\nRead-only, reset value `0`. Fields: [`R`](smem_dout_mode::R)."]
pub type SMEM_DOUT_MODE = crate::Reg<smem_dout_mode::SMEM_DOUT_MODE_SPEC>;
#[doc = "MSPI external RAM output timing adjustment control register"]
pub mod smem_dout_mode;
#[doc = "MSPI external RAM ECC and SPI CS timing control register\n\nRead-only, reset value `0xb084`. Fields: [`R`](smem_ac::R)."]
pub type SMEM_AC = crate::Reg<smem_ac::SMEM_AC_SPEC>;
#[doc = "MSPI external RAM ECC and SPI CS timing control register"]
pub mod smem_ac;
#[doc = "SPI0 clock gate register\n\nRead-write, reset value `0x03`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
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
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut1::R)."]
pub type NAND_FLASH_CMD_LUT1 = crate::Reg<nand_flash_cmd_lut1::NAND_FLASH_CMD_LUT1_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut1;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut2::R)."]
pub type NAND_FLASH_CMD_LUT2 = crate::Reg<nand_flash_cmd_lut2::NAND_FLASH_CMD_LUT2_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut2;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut3::R)."]
pub type NAND_FLASH_CMD_LUT3 = crate::Reg<nand_flash_cmd_lut3::NAND_FLASH_CMD_LUT3_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut3;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut4::R)."]
pub type NAND_FLASH_CMD_LUT4 = crate::Reg<nand_flash_cmd_lut4::NAND_FLASH_CMD_LUT4_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut4;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut5::R)."]
pub type NAND_FLASH_CMD_LUT5 = crate::Reg<nand_flash_cmd_lut5::NAND_FLASH_CMD_LUT5_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut5;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut6::R)."]
pub type NAND_FLASH_CMD_LUT6 = crate::Reg<nand_flash_cmd_lut6::NAND_FLASH_CMD_LUT6_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut6;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut7::R)."]
pub type NAND_FLASH_CMD_LUT7 = crate::Reg<nand_flash_cmd_lut7::NAND_FLASH_CMD_LUT7_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut7;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut8::R)."]
pub type NAND_FLASH_CMD_LUT8 = crate::Reg<nand_flash_cmd_lut8::NAND_FLASH_CMD_LUT8_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut8;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut9::R)."]
pub type NAND_FLASH_CMD_LUT9 = crate::Reg<nand_flash_cmd_lut9::NAND_FLASH_CMD_LUT9_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut9;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut10::R)."]
pub type NAND_FLASH_CMD_LUT10 = crate::Reg<nand_flash_cmd_lut10::NAND_FLASH_CMD_LUT10_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut10;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut11::R)."]
pub type NAND_FLASH_CMD_LUT11 = crate::Reg<nand_flash_cmd_lut11::NAND_FLASH_CMD_LUT11_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut11;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut12::R)."]
pub type NAND_FLASH_CMD_LUT12 = crate::Reg<nand_flash_cmd_lut12::NAND_FLASH_CMD_LUT12_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut12;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut13::R)."]
pub type NAND_FLASH_CMD_LUT13 = crate::Reg<nand_flash_cmd_lut13::NAND_FLASH_CMD_LUT13_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut13;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut14::R)."]
pub type NAND_FLASH_CMD_LUT14 = crate::Reg<nand_flash_cmd_lut14::NAND_FLASH_CMD_LUT14_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut14;
#[doc = "MSPI NAND FLASH CMD LUT control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_cmd_lut15::R)."]
pub type NAND_FLASH_CMD_LUT15 = crate::Reg<nand_flash_cmd_lut15::NAND_FLASH_CMD_LUT15_SPEC>;
#[doc = "MSPI NAND FLASH CMD LUT control register"]
pub mod nand_flash_cmd_lut15;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq0::R)."]
pub type NAND_FLASH_SPI_SEQ0 = crate::Reg<nand_flash_spi_seq0::NAND_FLASH_SPI_SEQ0_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq0;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq1::R)."]
pub type NAND_FLASH_SPI_SEQ1 = crate::Reg<nand_flash_spi_seq1::NAND_FLASH_SPI_SEQ1_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq1;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq2::R)."]
pub type NAND_FLASH_SPI_SEQ2 = crate::Reg<nand_flash_spi_seq2::NAND_FLASH_SPI_SEQ2_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq2;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq3::R)."]
pub type NAND_FLASH_SPI_SEQ3 = crate::Reg<nand_flash_spi_seq3::NAND_FLASH_SPI_SEQ3_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq3;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq4::R)."]
pub type NAND_FLASH_SPI_SEQ4 = crate::Reg<nand_flash_spi_seq4::NAND_FLASH_SPI_SEQ4_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq4;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq5::R)."]
pub type NAND_FLASH_SPI_SEQ5 = crate::Reg<nand_flash_spi_seq5::NAND_FLASH_SPI_SEQ5_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq5;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq6::R)."]
pub type NAND_FLASH_SPI_SEQ6 = crate::Reg<nand_flash_spi_seq6::NAND_FLASH_SPI_SEQ6_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq6;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq7::R)."]
pub type NAND_FLASH_SPI_SEQ7 = crate::Reg<nand_flash_spi_seq7::NAND_FLASH_SPI_SEQ7_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq7;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq8::R)."]
pub type NAND_FLASH_SPI_SEQ8 = crate::Reg<nand_flash_spi_seq8::NAND_FLASH_SPI_SEQ8_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq8;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq9::R)."]
pub type NAND_FLASH_SPI_SEQ9 = crate::Reg<nand_flash_spi_seq9::NAND_FLASH_SPI_SEQ9_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq9;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq10::R)."]
pub type NAND_FLASH_SPI_SEQ10 = crate::Reg<nand_flash_spi_seq10::NAND_FLASH_SPI_SEQ10_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq10;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq11::R)."]
pub type NAND_FLASH_SPI_SEQ11 = crate::Reg<nand_flash_spi_seq11::NAND_FLASH_SPI_SEQ11_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq11;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq12::R)."]
pub type NAND_FLASH_SPI_SEQ12 = crate::Reg<nand_flash_spi_seq12::NAND_FLASH_SPI_SEQ12_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq12;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq13::R)."]
pub type NAND_FLASH_SPI_SEQ13 = crate::Reg<nand_flash_spi_seq13::NAND_FLASH_SPI_SEQ13_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq13;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq14::R)."]
pub type NAND_FLASH_SPI_SEQ14 = crate::Reg<nand_flash_spi_seq14::NAND_FLASH_SPI_SEQ14_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq14;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq15::R)."]
pub type NAND_FLASH_SPI_SEQ15 = crate::Reg<nand_flash_spi_seq15::NAND_FLASH_SPI_SEQ15_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq15;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq16::R)."]
pub type NAND_FLASH_SPI_SEQ16 = crate::Reg<nand_flash_spi_seq16::NAND_FLASH_SPI_SEQ16_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq16;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq17::R)."]
pub type NAND_FLASH_SPI_SEQ17 = crate::Reg<nand_flash_spi_seq17::NAND_FLASH_SPI_SEQ17_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq17;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq18::R)."]
pub type NAND_FLASH_SPI_SEQ18 = crate::Reg<nand_flash_spi_seq18::NAND_FLASH_SPI_SEQ18_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq18;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq19::R)."]
pub type NAND_FLASH_SPI_SEQ19 = crate::Reg<nand_flash_spi_seq19::NAND_FLASH_SPI_SEQ19_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq19;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq20::R)."]
pub type NAND_FLASH_SPI_SEQ20 = crate::Reg<nand_flash_spi_seq20::NAND_FLASH_SPI_SEQ20_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq20;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq21::R)."]
pub type NAND_FLASH_SPI_SEQ21 = crate::Reg<nand_flash_spi_seq21::NAND_FLASH_SPI_SEQ21_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq21;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq22::R)."]
pub type NAND_FLASH_SPI_SEQ22 = crate::Reg<nand_flash_spi_seq22::NAND_FLASH_SPI_SEQ22_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq22;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq23::R)."]
pub type NAND_FLASH_SPI_SEQ23 = crate::Reg<nand_flash_spi_seq23::NAND_FLASH_SPI_SEQ23_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq23;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq24::R)."]
pub type NAND_FLASH_SPI_SEQ24 = crate::Reg<nand_flash_spi_seq24::NAND_FLASH_SPI_SEQ24_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq24;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq25::R)."]
pub type NAND_FLASH_SPI_SEQ25 = crate::Reg<nand_flash_spi_seq25::NAND_FLASH_SPI_SEQ25_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq25;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq26::R)."]
pub type NAND_FLASH_SPI_SEQ26 = crate::Reg<nand_flash_spi_seq26::NAND_FLASH_SPI_SEQ26_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq26;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq27::R)."]
pub type NAND_FLASH_SPI_SEQ27 = crate::Reg<nand_flash_spi_seq27::NAND_FLASH_SPI_SEQ27_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq27;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq28::R)."]
pub type NAND_FLASH_SPI_SEQ28 = crate::Reg<nand_flash_spi_seq28::NAND_FLASH_SPI_SEQ28_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq28;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq29::R)."]
pub type NAND_FLASH_SPI_SEQ29 = crate::Reg<nand_flash_spi_seq29::NAND_FLASH_SPI_SEQ29_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq29;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq30::R)."]
pub type NAND_FLASH_SPI_SEQ30 = crate::Reg<nand_flash_spi_seq30::NAND_FLASH_SPI_SEQ30_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq30;
#[doc = "NAND FLASH SPI SEQ control register\n\nRead-only, reset value `0`. Fields: [`R`](nand_flash_spi_seq31::R)."]
pub type NAND_FLASH_SPI_SEQ31 = crate::Reg<nand_flash_spi_seq31::NAND_FLASH_SPI_SEQ31_SPEC>;
#[doc = "NAND FLASH SPI SEQ control register"]
pub mod nand_flash_spi_seq31;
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
pub use crate::dma::{date as xts_date, DATE as XTS_DATE};
#[doc = "MSPI-MMU item content register\n\nRead-write, reset value `0`. Fields: [`R`](mmu_item_content::R), [`W`](mmu_item_content::W)."]
pub type MMU_ITEM_CONTENT = crate::Reg<mmu_item_content::MMU_ITEM_CONTENT_SPEC>;
#[doc = "MSPI-MMU item content register"]
pub mod mmu_item_content;
#[doc = "MSPI-MMU item index register\n\nRead-write, reset value `0`. Fields: [`R`](mmu_item_index::R), [`W`](mmu_item_index::W)."]
pub type MMU_ITEM_INDEX = crate::Reg<mmu_item_index::MMU_ITEM_INDEX_SPEC>;
#[doc = "MSPI-MMU item index register"]
pub mod mmu_item_index;
#[doc = "MSPI MMU power control register\n\nRead-write, reset value `0x1320_0004`. Fields: [`R`](mmu_power_ctrl::R), [`W`](mmu_power_ctrl::W)."]
pub type MMU_POWER_CTRL = crate::Reg<mmu_power_ctrl::MMU_POWER_CTRL_SPEC>;
#[doc = "MSPI MMU power control register"]
pub mod mmu_power_ctrl;
#[doc = "SPI memory cryption DPA register\n\nRead-write, reset value `0x0f`. Fields: [`R`](dpa_ctrl::R), [`W`](dpa_ctrl::W)."]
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
pub use crate::dma::{date, DATE};
