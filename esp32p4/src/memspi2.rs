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
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn ctrl(self) -> CTRL {
        unsafe { <CTRL>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn ctrl1(self) -> CTRL1 {
        unsafe { <CTRL1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn ctrl2(self) -> CTRL2 {
        unsafe { <CTRL2>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn clock(self) -> CLOCK {
        unsafe { <CLOCK>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn user(self) -> USER {
        unsafe { <USER>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn user1(self) -> USER1 {
        unsafe { <USER1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn user2(self) -> USER2 {
        unsafe { <USER2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn rd_status(self) -> RD_STATUS {
        unsafe { <RD_STATUS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn misc(self) -> MISC {
        unsafe { <MISC>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn cache_fctrl(self) -> CACHE_FCTRL {
        unsafe { <CACHE_FCTRL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn cache_sctrl(self) -> CACHE_SCTRL {
        unsafe { <CACHE_SCTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn sram_cmd(self) -> SRAM_CMD {
        unsafe { <SRAM_CMD>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn sram_drd_cmd(self) -> SRAM_DRD_CMD {
        unsafe { <SRAM_DRD_CMD>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn sram_dwr_cmd(self) -> SRAM_DWR_CMD {
        unsafe { <SRAM_DWR_CMD>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn sram_clk(self) -> SRAM_CLK {
        unsafe { <SRAM_CLK>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn fsm(self) -> FSM {
        unsafe { <FSM>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn ddr(self) -> DDR {
        unsafe { <DDR>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn smem_ddr(self) -> SMEM_DDR {
        unsafe { <SMEM_DDR>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - "]
    #[inline(always)]
    pub const fn dll_dly_db(self) -> DLL_DLY_DB {
        unsafe { <DLL_DLY_DB>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - "]
    #[inline(always)]
    pub const fn dll_db_st0(self) -> DLL_DB_ST0 {
        unsafe { <DLL_DB_ST0>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - "]
    #[inline(always)]
    pub const fn dll_db_st1(self) -> DLL_DB_ST1 {
        unsafe { <DLL_DB_ST1>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0x100..0x110 - "]
    #[inline(always)]
    pub const fn fmem_pms_attr(self, n: usize) -> FMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(256 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x110 - "]
    #[inline(always)]
    pub fn fmem_pms_attr_iter(self) -> crate::ArrayIter<FMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 4, 4) }
    }
    #[doc = "0x110..0x120 - "]
    #[inline(always)]
    pub const fn fmem_pms_addr(self, n: usize) -> FMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(272 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x110..0x120 - "]
    #[inline(always)]
    pub fn fmem_pms_addr_iter(self) -> crate::ArrayIter<FMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(272), 4, 4) }
    }
    #[doc = "0x120..0x130 - "]
    #[inline(always)]
    pub const fn fmem_pms_size(self, n: usize) -> FMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <FMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(288 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x120..0x130 - "]
    #[inline(always)]
    pub fn fmem_pms_size_iter(self) -> crate::ArrayIter<FMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(288), 4, 4) }
    }
    #[doc = "0x130..0x140 - "]
    #[inline(always)]
    pub const fn smem_pms_attr(self, n: usize) -> SMEM_PMS_ATTR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SMEM_PMS_ATTR>::from_ptr(self.ptr.wrapping_add(304 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x130..0x140 - "]
    #[inline(always)]
    pub fn smem_pms_attr_iter(self) -> crate::ArrayIter<SMEM_PMS_ATTR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(304), 4, 4) }
    }
    #[doc = "0x140..0x150 - "]
    #[inline(always)]
    pub const fn smem_pms_addr(self, n: usize) -> SMEM_PMS_ADDR {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SMEM_PMS_ADDR>::from_ptr(self.ptr.wrapping_add(320 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x140..0x150 - "]
    #[inline(always)]
    pub fn smem_pms_addr_iter(self) -> crate::ArrayIter<SMEM_PMS_ADDR> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(320), 4, 4) }
    }
    #[doc = "0x150..0x160 - "]
    #[inline(always)]
    pub const fn smem_pms_size(self, n: usize) -> SMEM_PMS_SIZE {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <SMEM_PMS_SIZE>::from_ptr(self.ptr.wrapping_add(336 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x150..0x160 - "]
    #[inline(always)]
    pub fn smem_pms_size_iter(self) -> crate::ArrayIter<SMEM_PMS_SIZE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(336), 4, 4) }
    }
    #[doc = "0x164 - "]
    #[inline(always)]
    pub const fn pms_reject(self) -> PMS_REJECT {
        unsafe { <PMS_REJECT>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - "]
    #[inline(always)]
    pub const fn ecc_ctrl(self) -> ECC_CTRL {
        unsafe { <ECC_CTRL>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - "]
    #[inline(always)]
    pub const fn ecc_err_addr(self) -> ECC_ERR_ADDR {
        unsafe { <ECC_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - "]
    #[inline(always)]
    pub const fn axi_err_addr(self) -> AXI_ERR_ADDR {
        unsafe { <AXI_ERR_ADDR>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - "]
    #[inline(always)]
    pub const fn smem_ecc_ctrl(self) -> SMEM_ECC_CTRL {
        unsafe { <SMEM_ECC_CTRL>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - "]
    #[inline(always)]
    pub const fn smem_axi_addr_ctrl(self) -> SMEM_AXI_ADDR_CTRL {
        unsafe { <SMEM_AXI_ADDR_CTRL>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - "]
    #[inline(always)]
    pub const fn axi_err_resp_en(self) -> AXI_ERR_RESP_EN {
        unsafe { <AXI_ERR_RESP_EN>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - "]
    #[inline(always)]
    pub const fn timing_cali(self) -> TIMING_CALI {
        unsafe { <TIMING_CALI>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - "]
    #[inline(always)]
    pub const fn din_mode(self) -> DIN_MODE {
        unsafe { <DIN_MODE>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - "]
    #[inline(always)]
    pub const fn din_num(self) -> DIN_NUM {
        unsafe { <DIN_NUM>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - "]
    #[inline(always)]
    pub const fn dout_mode(self) -> DOUT_MODE {
        unsafe { <DOUT_MODE>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - "]
    #[inline(always)]
    pub const fn smem_timing_cali(self) -> SMEM_TIMING_CALI {
        unsafe { <SMEM_TIMING_CALI>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - "]
    #[inline(always)]
    pub const fn smem_din_mode(self) -> SMEM_DIN_MODE {
        unsafe { <SMEM_DIN_MODE>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - "]
    #[inline(always)]
    pub const fn smem_din_num(self) -> SMEM_DIN_NUM {
        unsafe { <SMEM_DIN_NUM>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - "]
    #[inline(always)]
    pub const fn smem_dout_mode(self) -> SMEM_DOUT_MODE {
        unsafe { <SMEM_DOUT_MODE>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - "]
    #[inline(always)]
    pub const fn smem_ac(self) -> SMEM_AC {
        unsafe { <SMEM_AC>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - "]
    #[inline(always)]
    pub const fn smem_din_hex_mode(self) -> SMEM_DIN_HEX_MODE {
        unsafe { <SMEM_DIN_HEX_MODE>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - "]
    #[inline(always)]
    pub const fn smem_din_hex_num(self) -> SMEM_DIN_HEX_NUM {
        unsafe { <SMEM_DIN_HEX_NUM>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - "]
    #[inline(always)]
    pub const fn smem_dout_hex_mode(self) -> SMEM_DOUT_HEX_MODE {
        unsafe { <SMEM_DOUT_HEX_MODE>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x200 - "]
    #[inline(always)]
    pub const fn clock_gate(self) -> CLOCK_GATE {
        unsafe { <CLOCK_GATE>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x300 - "]
    #[inline(always)]
    pub const fn xts_plain_base(self) -> XTS_PLAIN_BASE {
        unsafe { <XTS_PLAIN_BASE>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x340 - "]
    #[inline(always)]
    pub const fn xts_linesize(self) -> XTS_LINESIZE {
        unsafe { <XTS_LINESIZE>::from_ptr(self.ptr.wrapping_add(832).cast()) }
    }
    #[doc = "0x344 - "]
    #[inline(always)]
    pub const fn xts_destination(self) -> XTS_DESTINATION {
        unsafe { <XTS_DESTINATION>::from_ptr(self.ptr.wrapping_add(836).cast()) }
    }
    #[doc = "0x348 - "]
    #[inline(always)]
    pub const fn xts_physical_address(self) -> XTS_PHYSICAL_ADDRESS {
        unsafe { <XTS_PHYSICAL_ADDRESS>::from_ptr(self.ptr.wrapping_add(840).cast()) }
    }
    #[doc = "0x34c - "]
    #[inline(always)]
    pub const fn xts_trigger(self) -> XTS_TRIGGER {
        unsafe { <XTS_TRIGGER>::from_ptr(self.ptr.wrapping_add(844).cast()) }
    }
    #[doc = "0x350 - "]
    #[inline(always)]
    pub const fn xts_release(self) -> XTS_RELEASE {
        unsafe { <XTS_RELEASE>::from_ptr(self.ptr.wrapping_add(848).cast()) }
    }
    #[doc = "0x354 - "]
    #[inline(always)]
    pub const fn xts_destroy(self) -> XTS_DESTROY {
        unsafe { <XTS_DESTROY>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - "]
    #[inline(always)]
    pub const fn xts_state(self) -> XTS_STATE {
        unsafe { <XTS_STATE>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x35c - "]
    #[inline(always)]
    pub const fn xts_date(self) -> XTS_DATE {
        unsafe { <XTS_DATE>::from_ptr(self.ptr.wrapping_add(860).cast()) }
    }
    #[doc = "0x37c - "]
    #[inline(always)]
    pub const fn mmu_item_content(self) -> MMU_ITEM_CONTENT {
        unsafe { <MMU_ITEM_CONTENT>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - "]
    #[inline(always)]
    pub const fn mmu_item_index(self) -> MMU_ITEM_INDEX {
        unsafe { <MMU_ITEM_INDEX>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x384 - "]
    #[inline(always)]
    pub const fn mmu_power_ctrl(self) -> MMU_POWER_CTRL {
        unsafe { <MMU_POWER_CTRL>::from_ptr(self.ptr.wrapping_add(900).cast()) }
    }
    #[doc = "0x388 - "]
    #[inline(always)]
    pub const fn dpa_ctrl(self) -> DPA_CTRL {
        unsafe { <DPA_CTRL>::from_ptr(self.ptr.wrapping_add(904).cast()) }
    }
    #[doc = "0x38c - "]
    #[inline(always)]
    pub const fn xts_pseudo_round_conf(self) -> XTS_PSEUDO_ROUND_CONF {
        unsafe { <XTS_PSEUDO_ROUND_CONF>::from_ptr(self.ptr.wrapping_add(908).cast()) }
    }
    #[doc = "0x3f0 - "]
    #[inline(always)]
    pub const fn registerrnd_eco_high(self) -> REGISTERRND_ECO_HIGH {
        unsafe { <REGISTERRND_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(1008).cast()) }
    }
    #[doc = "0x3f4 - "]
    #[inline(always)]
    pub const fn registerrnd_eco_low(self) -> REGISTERRND_ECO_LOW {
        unsafe { <REGISTERRND_ECO_LOW>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3fc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Read-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = ""]
pub mod cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl::R), [`W`](ctrl::W)."]
pub type CTRL = crate::Reg<ctrl::CTRL_SPEC>;
#[doc = ""]
pub mod ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl1::R), [`W`](ctrl1::W)."]
pub type CTRL1 = crate::Reg<ctrl1::CTRL1_SPEC>;
#[doc = ""]
pub mod ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ctrl2::R), [`W`](ctrl2::W)."]
pub type CTRL2 = crate::Reg<ctrl2::CTRL2_SPEC>;
#[doc = ""]
pub mod ctrl2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clock::R), [`W`](clock::W)."]
pub type CLOCK = crate::Reg<clock::CLOCK_SPEC>;
#[doc = ""]
pub mod clock;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user::R), [`W`](user::W)."]
pub type USER = crate::Reg<user::USER_SPEC>;
#[doc = ""]
pub mod user;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user1::R), [`W`](user1::W)."]
pub type USER1 = crate::Reg<user1::USER1_SPEC>;
#[doc = ""]
pub mod user1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](user2::R), [`W`](user2::W)."]
pub type USER2 = crate::Reg<user2::USER2_SPEC>;
#[doc = ""]
pub mod user2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](rd_status::R), [`W`](rd_status::W)."]
pub type RD_STATUS = crate::Reg<rd_status::RD_STATUS_SPEC>;
#[doc = ""]
pub mod rd_status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](misc::R), [`W`](misc::W)."]
pub type MISC = crate::Reg<misc::MISC_SPEC>;
#[doc = ""]
pub mod misc;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_fctrl::R), [`W`](cache_fctrl::W)."]
pub type CACHE_FCTRL = crate::Reg<cache_fctrl::CACHE_FCTRL_SPEC>;
#[doc = ""]
pub mod cache_fctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cache_sctrl::R), [`W`](cache_sctrl::W)."]
pub type CACHE_SCTRL = crate::Reg<cache_sctrl::CACHE_SCTRL_SPEC>;
#[doc = ""]
pub mod cache_sctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_cmd::R), [`W`](sram_cmd::W)."]
pub type SRAM_CMD = crate::Reg<sram_cmd::SRAM_CMD_SPEC>;
#[doc = ""]
pub mod sram_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_drd_cmd::R), [`W`](sram_drd_cmd::W)."]
pub type SRAM_DRD_CMD = crate::Reg<sram_drd_cmd::SRAM_DRD_CMD_SPEC>;
#[doc = ""]
pub mod sram_drd_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_dwr_cmd::R), [`W`](sram_dwr_cmd::W)."]
pub type SRAM_DWR_CMD = crate::Reg<sram_dwr_cmd::SRAM_DWR_CMD_SPEC>;
#[doc = ""]
pub mod sram_dwr_cmd;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sram_clk::R), [`W`](sram_clk::W)."]
pub type SRAM_CLK = crate::Reg<sram_clk::SRAM_CLK_SPEC>;
#[doc = ""]
pub mod sram_clk;
#[doc = "Read-write, reset value `0`. Fields: [`R`](fsm::R), [`W`](fsm::W)."]
pub type FSM = crate::Reg<fsm::FSM_SPEC>;
#[doc = ""]
pub mod fsm;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ddr::R), [`W`](ddr::W)."]
pub type DDR = crate::Reg<ddr::DDR_SPEC>;
#[doc = ""]
pub mod ddr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_ddr::R), [`W`](smem_ddr::W)."]
pub type SMEM_DDR = crate::Reg<smem_ddr::SMEM_DDR_SPEC>;
#[doc = ""]
pub mod smem_ddr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dll_dly_db::R), [`W`](dll_dly_db::W)."]
pub type DLL_DLY_DB = crate::Reg<dll_dly_db::DLL_DLY_DB_SPEC>;
#[doc = ""]
pub mod dll_dly_db;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dll_db_st0::R)."]
pub type DLL_DB_ST0 = crate::Reg<dll_db_st0::DLL_DB_ST0_SPEC>;
#[doc = ""]
pub mod dll_db_st0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dll_db_st1::R)."]
pub type DLL_DB_ST1 = crate::Reg<dll_db_st1::DLL_DB_ST1_SPEC>;
#[doc = ""]
pub mod dll_db_st1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](fmem_pms_attr::R), [`W`](fmem_pms_attr::W)."]
pub type FMEM_PMS_ATTR = crate::Reg<fmem_pms_attr::FMEM_PMS_ATTR_SPEC>;
#[doc = ""]
pub mod fmem_pms_attr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](fmem_pms_addr::R), [`W`](fmem_pms_addr::W)."]
pub type FMEM_PMS_ADDR = crate::Reg<fmem_pms_addr::FMEM_PMS_ADDR_SPEC>;
#[doc = ""]
pub mod fmem_pms_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](fmem_pms_size::R), [`W`](fmem_pms_size::W)."]
pub type FMEM_PMS_SIZE = crate::Reg<fmem_pms_size::FMEM_PMS_SIZE_SPEC>;
#[doc = ""]
pub mod fmem_pms_size;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_pms_attr::R), [`W`](smem_pms_attr::W)."]
pub type SMEM_PMS_ATTR = crate::Reg<smem_pms_attr::SMEM_PMS_ATTR_SPEC>;
#[doc = ""]
pub mod smem_pms_attr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_pms_addr::R), [`W`](smem_pms_addr::W)."]
pub type SMEM_PMS_ADDR = crate::Reg<smem_pms_addr::SMEM_PMS_ADDR_SPEC>;
#[doc = ""]
pub mod smem_pms_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_pms_size::R), [`W`](smem_pms_size::W)."]
pub type SMEM_PMS_SIZE = crate::Reg<smem_pms_size::SMEM_PMS_SIZE_SPEC>;
#[doc = ""]
pub mod smem_pms_size;
#[doc = "Read-write, reset value `0`. Fields: [`R`](pms_reject::R), [`W`](pms_reject::W)."]
pub type PMS_REJECT = crate::Reg<pms_reject::PMS_REJECT_SPEC>;
#[doc = ""]
pub mod pms_reject;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ecc_ctrl::R), [`W`](ecc_ctrl::W)."]
pub type ECC_CTRL = crate::Reg<ecc_ctrl::ECC_CTRL_SPEC>;
#[doc = ""]
pub mod ecc_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](ecc_err_addr::R), [`W`](ecc_err_addr::W)."]
pub type ECC_ERR_ADDR = crate::Reg<ecc_err_addr::ECC_ERR_ADDR_SPEC>;
#[doc = ""]
pub mod ecc_err_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](axi_err_addr::R), [`W`](axi_err_addr::W)."]
pub type AXI_ERR_ADDR = crate::Reg<axi_err_addr::AXI_ERR_ADDR_SPEC>;
#[doc = ""]
pub mod axi_err_addr;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_ecc_ctrl::R), [`W`](smem_ecc_ctrl::W)."]
pub type SMEM_ECC_CTRL = crate::Reg<smem_ecc_ctrl::SMEM_ECC_CTRL_SPEC>;
#[doc = ""]
pub mod smem_ecc_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](smem_axi_addr_ctrl::R)."]
pub type SMEM_AXI_ADDR_CTRL = crate::Reg<smem_axi_addr_ctrl::SMEM_AXI_ADDR_CTRL_SPEC>;
#[doc = ""]
pub mod smem_axi_addr_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](axi_err_resp_en::R), [`W`](axi_err_resp_en::W)."]
pub type AXI_ERR_RESP_EN = crate::Reg<axi_err_resp_en::AXI_ERR_RESP_EN_SPEC>;
#[doc = ""]
pub mod axi_err_resp_en;
#[doc = "Read-write, reset value `0`. Fields: [`R`](timing_cali::R), [`W`](timing_cali::W)."]
pub type TIMING_CALI = crate::Reg<timing_cali::TIMING_CALI_SPEC>;
#[doc = ""]
pub mod timing_cali;
#[doc = "Read-write, reset value `0`. Fields: [`R`](din_mode::R), [`W`](din_mode::W)."]
pub type DIN_MODE = crate::Reg<din_mode::DIN_MODE_SPEC>;
#[doc = ""]
pub mod din_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](din_num::R), [`W`](din_num::W)."]
pub type DIN_NUM = crate::Reg<din_num::DIN_NUM_SPEC>;
#[doc = ""]
pub mod din_num;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dout_mode::R), [`W`](dout_mode::W)."]
pub type DOUT_MODE = crate::Reg<dout_mode::DOUT_MODE_SPEC>;
#[doc = ""]
pub mod dout_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_timing_cali::R), [`W`](smem_timing_cali::W)."]
pub type SMEM_TIMING_CALI = crate::Reg<smem_timing_cali::SMEM_TIMING_CALI_SPEC>;
#[doc = ""]
pub mod smem_timing_cali;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_din_mode::R), [`W`](smem_din_mode::W)."]
pub type SMEM_DIN_MODE = crate::Reg<smem_din_mode::SMEM_DIN_MODE_SPEC>;
#[doc = ""]
pub mod smem_din_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_din_num::R), [`W`](smem_din_num::W)."]
pub type SMEM_DIN_NUM = crate::Reg<smem_din_num::SMEM_DIN_NUM_SPEC>;
#[doc = ""]
pub mod smem_din_num;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_dout_mode::R), [`W`](smem_dout_mode::W)."]
pub type SMEM_DOUT_MODE = crate::Reg<smem_dout_mode::SMEM_DOUT_MODE_SPEC>;
#[doc = ""]
pub mod smem_dout_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_ac::R), [`W`](smem_ac::W)."]
pub type SMEM_AC = crate::Reg<smem_ac::SMEM_AC_SPEC>;
#[doc = ""]
pub mod smem_ac;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_din_hex_mode::R), [`W`](smem_din_hex_mode::W)."]
pub type SMEM_DIN_HEX_MODE = crate::Reg<smem_din_hex_mode::SMEM_DIN_HEX_MODE_SPEC>;
#[doc = ""]
pub mod smem_din_hex_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_din_hex_num::R), [`W`](smem_din_hex_num::W)."]
pub type SMEM_DIN_HEX_NUM = crate::Reg<smem_din_hex_num::SMEM_DIN_HEX_NUM_SPEC>;
#[doc = ""]
pub mod smem_din_hex_num;
#[doc = "Read-write, reset value `0`. Fields: [`R`](smem_dout_hex_mode::R), [`W`](smem_dout_hex_mode::W)."]
pub type SMEM_DOUT_HEX_MODE = crate::Reg<smem_dout_hex_mode::SMEM_DOUT_HEX_MODE_SPEC>;
#[doc = ""]
pub mod smem_dout_hex_mode;
#[doc = "Read-write, reset value `0`. Fields: [`R`](clock_gate::R), [`W`](clock_gate::W)."]
pub type CLOCK_GATE = crate::Reg<clock_gate::CLOCK_GATE_SPEC>;
#[doc = ""]
pub mod clock_gate;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_plain_base::R), [`W`](xts_plain_base::W)."]
pub type XTS_PLAIN_BASE = crate::Reg<xts_plain_base::XTS_PLAIN_BASE_SPEC>;
#[doc = ""]
pub mod xts_plain_base;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_linesize::R), [`W`](xts_linesize::W)."]
pub type XTS_LINESIZE = crate::Reg<xts_linesize::XTS_LINESIZE_SPEC>;
#[doc = ""]
pub mod xts_linesize;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_destination::R), [`W`](xts_destination::W)."]
pub type XTS_DESTINATION = crate::Reg<xts_destination::XTS_DESTINATION_SPEC>;
#[doc = ""]
pub mod xts_destination;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_physical_address::R), [`W`](xts_physical_address::W)."]
pub type XTS_PHYSICAL_ADDRESS = crate::Reg<xts_physical_address::XTS_PHYSICAL_ADDRESS_SPEC>;
#[doc = ""]
pub mod xts_physical_address;
#[doc = "Write-only, reset value `0`. Fields: [`W`](xts_trigger::W)."]
pub type XTS_TRIGGER = crate::Reg<xts_trigger::XTS_TRIGGER_SPEC>;
#[doc = ""]
pub mod xts_trigger;
#[doc = "Write-only, reset value `0`. Fields: [`W`](xts_release::W)."]
pub type XTS_RELEASE = crate::Reg<xts_release::XTS_RELEASE_SPEC>;
#[doc = ""]
pub mod xts_release;
#[doc = "Write-only, reset value `0`. Fields: [`W`](xts_destroy::W)."]
pub type XTS_DESTROY = crate::Reg<xts_destroy::XTS_DESTROY_SPEC>;
#[doc = ""]
pub mod xts_destroy;
#[doc = "Read-only, reset value `0`. Fields: [`R`](xts_state::R)."]
pub type XTS_STATE = crate::Reg<xts_state::XTS_STATE_SPEC>;
#[doc = ""]
pub mod xts_state;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_date::R), [`W`](xts_date::W)."]
pub type XTS_DATE = crate::Reg<xts_date::XTS_DATE_SPEC>;
#[doc = ""]
pub mod xts_date;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mmu_item_content::R), [`W`](mmu_item_content::W)."]
pub type MMU_ITEM_CONTENT = crate::Reg<mmu_item_content::MMU_ITEM_CONTENT_SPEC>;
#[doc = ""]
pub mod mmu_item_content;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mmu_item_index::R), [`W`](mmu_item_index::W)."]
pub type MMU_ITEM_INDEX = crate::Reg<mmu_item_index::MMU_ITEM_INDEX_SPEC>;
#[doc = ""]
pub mod mmu_item_index;
#[doc = "Read-write, reset value `0`. Fields: [`R`](mmu_power_ctrl::R), [`W`](mmu_power_ctrl::W)."]
pub type MMU_POWER_CTRL = crate::Reg<mmu_power_ctrl::MMU_POWER_CTRL_SPEC>;
#[doc = ""]
pub mod mmu_power_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](dpa_ctrl::R), [`W`](dpa_ctrl::W)."]
pub type DPA_CTRL = crate::Reg<dpa_ctrl::DPA_CTRL_SPEC>;
#[doc = ""]
pub mod dpa_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](xts_pseudo_round_conf::R), [`W`](xts_pseudo_round_conf::W)."]
pub type XTS_PSEUDO_ROUND_CONF = crate::Reg<xts_pseudo_round_conf::XTS_PSEUDO_ROUND_CONF_SPEC>;
#[doc = ""]
pub mod xts_pseudo_round_conf;
#[doc = "Read-write, reset value `0`. Fields: [`R`](registerrnd_eco_high::R), [`W`](registerrnd_eco_high::W)."]
pub type REGISTERRND_ECO_HIGH = crate::Reg<registerrnd_eco_high::REGISTERRND_ECO_HIGH_SPEC>;
#[doc = ""]
pub mod registerrnd_eco_high;
#[doc = "Read-write, reset value `0`. Fields: [`R`](registerrnd_eco_low::R), [`W`](registerrnd_eco_low::W)."]
pub type REGISTERRND_ECO_LOW = crate::Reg<registerrnd_eco_low::REGISTERRND_ECO_LOW_SPEC>;
#[doc = ""]
pub mod registerrnd_eco_low;
#[doc = "Read-write, reset value `0`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = ""]
pub mod date;
