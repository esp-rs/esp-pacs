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
    #[doc = "0x00 - Parallel RX Sampling mode configuration register."]
    #[inline(always)]
    pub const fn rx_mode_cfg(self) -> RX_MODE_CFG {
        unsafe { <RX_MODE_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Parallel RX data configuration register."]
    #[inline(always)]
    pub const fn rx_data_cfg(self) -> RX_DATA_CFG {
        unsafe { <RX_DATA_CFG>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Parallel RX general configuration register."]
    #[inline(always)]
    pub const fn rx_genrl_cfg(self) -> RX_GENRL_CFG {
        unsafe { <RX_GENRL_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Parallel RX Start configuration register."]
    #[inline(always)]
    pub const fn rx_start_cfg(self) -> RX_START_CFG {
        unsafe { <RX_START_CFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Parallel TX data configuration register."]
    #[inline(always)]
    pub const fn tx_data_cfg(self) -> TX_DATA_CFG {
        unsafe { <TX_DATA_CFG>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Parallel TX Start configuration register."]
    #[inline(always)]
    pub const fn tx_start_cfg(self) -> TX_START_CFG {
        unsafe { <TX_START_CFG>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Parallel TX general configuration register."]
    #[inline(always)]
    pub const fn tx_genrl_cfg(self) -> TX_GENRL_CFG {
        unsafe { <TX_GENRL_CFG>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Parallel IO FIFO configuration register."]
    #[inline(always)]
    pub const fn fifo_cfg(self) -> FIFO_CFG {
        unsafe { <FIFO_CFG>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Parallel IO FIFO configuration register."]
    #[inline(always)]
    pub const fn reg_update(self) -> REG_UPDATE {
        unsafe { <REG_UPDATE>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Parallel IO module status register0."]
    #[inline(always)]
    pub const fn st(self) -> ST {
        unsafe { <ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Parallel IO interrupt enable singal configuration register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Parallel IO interrupt raw singal status register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Parallel IO interrupt singal status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Parallel IO interrupt clear singal configuration register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Parallel IO RX status register0"]
    #[inline(always)]
    pub const fn rx_st0(self) -> RX_ST0 {
        unsafe { <RX_ST0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Parallel IO RX status register1"]
    #[inline(always)]
    pub const fn rx_st1(self) -> RX_ST1 {
        unsafe { <RX_ST1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Parallel IO TX status register0"]
    #[inline(always)]
    pub const fn tx_st0(self) -> TX_ST0 {
        unsafe { <TX_ST0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Parallel IO RX clk configuration register"]
    #[inline(always)]
    pub const fn rx_clk_cfg(self) -> RX_CLK_CFG {
        unsafe { <RX_CLK_CFG>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Parallel IO TX clk configuration register"]
    #[inline(always)]
    pub const fn tx_clk_cfg(self) -> TX_CLK_CFG {
        unsafe { <TX_CLK_CFG>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Parallel IO tx_cs_o generate configuration"]
    #[inline(always)]
    pub const fn tx_cs_cfg(self) -> TX_CS_CFG {
        unsafe { <TX_CS_CFG>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x120 - Parallel IO clk configuration register"]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x3fc - Version register."]
    #[inline(always)]
    pub const fn version(self) -> VERSION {
        unsafe { <VERSION>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "Parallel RX Sampling mode configuration register.\n\nRead-write, reset value `0x00e0_0000`. Fields: [`R`](rx_mode_cfg::R), [`W`](rx_mode_cfg::W)."]
pub type RX_MODE_CFG = crate::Reg<rx_mode_cfg::RX_MODE_CFG_SPEC>;
#[doc = "Parallel RX Sampling mode configuration register."]
pub mod rx_mode_cfg;
#[doc = "Parallel RX data configuration register.\n\nRead-write, reset value `0x6000_0000`. Fields: [`R`](rx_data_cfg::R), [`W`](rx_data_cfg::W)."]
pub type RX_DATA_CFG = crate::Reg<rx_data_cfg::RX_DATA_CFG_SPEC>;
#[doc = "Parallel RX data configuration register."]
pub mod rx_data_cfg;
#[doc = "Parallel RX general configuration register.\n\nRead-write, reset value `0x21ff_e000`. Fields: [`R`](rx_genrl_cfg::R), [`W`](rx_genrl_cfg::W)."]
pub type RX_GENRL_CFG = crate::Reg<rx_genrl_cfg::RX_GENRL_CFG_SPEC>;
#[doc = "Parallel RX general configuration register."]
pub mod rx_genrl_cfg;
#[doc = "Parallel RX Start configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](rx_start_cfg::R), [`W`](rx_start_cfg::W)."]
pub type RX_START_CFG = crate::Reg<rx_start_cfg::RX_START_CFG_SPEC>;
#[doc = "Parallel RX Start configuration register."]
pub mod rx_start_cfg;
#[doc = "Parallel TX data configuration register.\n\nRead-write, reset value `0x6000_0000`. Fields: [`R`](tx_data_cfg::R), [`W`](tx_data_cfg::W)."]
pub type TX_DATA_CFG = crate::Reg<tx_data_cfg::TX_DATA_CFG_SPEC>;
#[doc = "Parallel TX data configuration register."]
pub mod tx_data_cfg;
#[doc = "Parallel TX Start configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](tx_start_cfg::R), [`W`](tx_start_cfg::W)."]
pub type TX_START_CFG = crate::Reg<tx_start_cfg::TX_START_CFG_SPEC>;
#[doc = "Parallel TX Start configuration register."]
pub mod tx_start_cfg;
#[doc = "Parallel TX general configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](tx_genrl_cfg::R), [`W`](tx_genrl_cfg::W)."]
pub type TX_GENRL_CFG = crate::Reg<tx_genrl_cfg::TX_GENRL_CFG_SPEC>;
#[doc = "Parallel TX general configuration register."]
pub mod tx_genrl_cfg;
#[doc = "Parallel IO FIFO configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](fifo_cfg::R), [`W`](fifo_cfg::W)."]
pub type FIFO_CFG = crate::Reg<fifo_cfg::FIFO_CFG_SPEC>;
#[doc = "Parallel IO FIFO configuration register."]
pub mod fifo_cfg;
#[doc = "Parallel IO FIFO configuration register.\n\nWrite-only, reset value `0`. Fields: [`W`](reg_update::W)."]
pub type REG_UPDATE = crate::Reg<reg_update::REG_UPDATE_SPEC>;
#[doc = "Parallel IO FIFO configuration register."]
pub mod reg_update;
#[doc = "Parallel IO module status register0.\n\nRead-only, reset value `0`. Fields: [`R`](st::R)."]
pub type ST = crate::Reg<st::ST_SPEC>;
#[doc = "Parallel IO module status register0."]
pub mod st;
#[doc = "Parallel IO interrupt enable singal configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "Parallel IO interrupt enable singal configuration register."]
pub mod int_ena;
#[doc = "Parallel IO interrupt raw singal status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "Parallel IO interrupt raw singal status register."]
pub mod int_raw;
#[doc = "Parallel IO interrupt singal status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "Parallel IO interrupt singal status register."]
pub mod int_st;
#[doc = "Parallel IO interrupt clear singal configuration register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "Parallel IO interrupt clear singal configuration register."]
pub mod int_clr;
#[doc = "Parallel IO RX status register0\n\nRead-only, reset value `0`. Fields: [`R`](rx_st0::R)."]
pub type RX_ST0 = crate::Reg<rx_st0::RX_ST0_SPEC>;
#[doc = "Parallel IO RX status register0"]
pub mod rx_st0;
#[doc = "Parallel IO RX status register1\n\nRead-only, reset value `0`. Fields: [`R`](rx_st1::R)."]
pub type RX_ST1 = crate::Reg<rx_st1::RX_ST1_SPEC>;
#[doc = "Parallel IO RX status register1"]
pub mod rx_st1;
#[doc = "Parallel IO TX status register0\n\nRead-only, reset value `0`. Fields: [`R`](tx_st0::R)."]
pub type TX_ST0 = crate::Reg<tx_st0::TX_ST0_SPEC>;
#[doc = "Parallel IO TX status register0"]
pub mod tx_st0;
#[doc = "Parallel IO RX clk configuration register\n\nRead-write, reset value `0`. Fields: [`R`](rx_clk_cfg::R), [`W`](rx_clk_cfg::W)."]
pub type RX_CLK_CFG = crate::Reg<rx_clk_cfg::RX_CLK_CFG_SPEC>;
#[doc = "Parallel IO RX clk configuration register"]
pub mod rx_clk_cfg;
#[doc = "Parallel IO TX clk configuration register\n\nRead-write, reset value `0`. Fields: [`R`](tx_clk_cfg::R), [`W`](tx_clk_cfg::W)."]
pub type TX_CLK_CFG = crate::Reg<tx_clk_cfg::TX_CLK_CFG_SPEC>;
#[doc = "Parallel IO TX clk configuration register"]
pub mod tx_clk_cfg;
#[doc = "Parallel IO tx_cs_o generate configuration\n\nRead-write, reset value `0`. Fields: [`R`](tx_cs_cfg::R), [`W`](tx_cs_cfg::W)."]
pub type TX_CS_CFG = crate::Reg<tx_cs_cfg::TX_CS_CFG_SPEC>;
#[doc = "Parallel IO tx_cs_o generate configuration"]
pub mod tx_cs_cfg;
#[doc = "Parallel IO clk configuration register\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Parallel IO clk configuration register"]
pub mod clk;
#[doc = "Version register.\n\nRead-write, reset value `0x0240_9230`. Fields: [`R`](version::R), [`W`](version::W)."]
pub type VERSION = crate::Reg<version::VERSION_SPEC>;
#[doc = "Version register."]
pub mod version;
