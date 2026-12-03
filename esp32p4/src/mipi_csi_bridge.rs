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
    #[doc = "0x00 - csi bridge register mapping unit clock gating."]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - csi bridge enable."]
    #[inline(always)]
    pub const fn csi_en(self) -> CSI_EN {
        unsafe { <CSI_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - dma request configuration."]
    #[inline(always)]
    pub const fn dma_req_cfg(self) -> DMA_REQ_CFG {
        unsafe { <DMA_REQ_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - csi bridge buffer control."]
    #[inline(always)]
    pub const fn buf_flow_ctl(self) -> BUF_FLOW_CTL {
        unsafe { <BUF_FLOW_CTL>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - pixel data type configuration."]
    #[inline(always)]
    pub const fn data_type_cfg(self) -> DATA_TYPE_CFG {
        unsafe { <DATA_TYPE_CFG>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - frame configuration."]
    #[inline(always)]
    pub const fn frame_cfg(self) -> FRAME_CFG {
        unsafe { <FRAME_CFG>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - data endianness order configuration."]
    #[inline(always)]
    pub const fn endian_mode(self) -> ENDIAN_MODE {
        unsafe { <ENDIAN_MODE>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - csi bridge interrupt raw."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - csi bridge interrupt clr."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - csi bridge interrupt st."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - csi bridge interrupt enable."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - DMA interval configuration."]
    #[inline(always)]
    pub const fn dma_req_interval(self) -> DMA_REQ_INTERVAL {
        unsafe { <DMA_REQ_INTERVAL>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - DMA block size configuration."]
    #[inline(always)]
    pub const fn dmablk_size(self) -> DMABLK_SIZE {
        unsafe { <DMABLK_SIZE>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - N/A"]
    #[inline(always)]
    pub const fn rdn_eco_cs(self) -> RDN_ECO_CS {
        unsafe { <RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - N/A"]
    #[inline(always)]
    pub const fn rdn_eco_low(self) -> RDN_ECO_LOW {
        unsafe { <RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - N/A"]
    #[inline(always)]
    pub const fn rdn_eco_high(self) -> RDN_ECO_HIGH {
        unsafe { <RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - csi host control by csi bridge."]
    #[inline(always)]
    pub const fn host_ctrl(self) -> HOST_CTRL {
        unsafe { <HOST_CTRL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - csi bridge buffer control."]
    #[inline(always)]
    pub const fn mem_ctrl(self) -> MEM_CTRL {
        unsafe { <MEM_CTRL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - CSI HOST color mode convert configuration."]
    #[inline(always)]
    pub const fn host_cm_ctrl(self) -> HOST_CM_CTRL {
        unsafe { <HOST_CM_CTRL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - CSI HOST color mode convert configuration."]
    #[inline(always)]
    pub const fn host_size_ctrl(self) -> HOST_SIZE_CTRL {
        unsafe { <HOST_SIZE_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
}
#[doc = "csi bridge register mapping unit clock gating.\n\nRead-write, reset value `0`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "csi bridge register mapping unit clock gating."]
pub mod clk_en;
#[doc = "csi bridge enable.\n\nRead-write, reset value `0`. Fields: [`R`](csi_en::R), [`W`](csi_en::W)."]
pub type CSI_EN = crate::Reg<csi_en::CSI_EN_SPEC>;
#[doc = "csi bridge enable."]
pub mod csi_en;
#[doc = "dma request configuration.\n\nRead-write, reset value `0x0002_0080`. Fields: [`R`](dma_req_cfg::R), [`W`](dma_req_cfg::W)."]
pub type DMA_REQ_CFG = crate::Reg<dma_req_cfg::DMA_REQ_CFG_SPEC>;
#[doc = "dma request configuration."]
pub mod dma_req_cfg;
#[doc = "csi bridge buffer control.\n\nRead-write, reset value `0x07f8`. Fields: [`R`](buf_flow_ctl::R), [`W`](buf_flow_ctl::W)."]
pub type BUF_FLOW_CTL = crate::Reg<buf_flow_ctl::BUF_FLOW_CTL_SPEC>;
#[doc = "csi bridge buffer control."]
pub mod buf_flow_ctl;
#[doc = "pixel data type configuration.\n\nRead-write, reset value `0x2f18`. Fields: [`R`](data_type_cfg::R), [`W`](data_type_cfg::W)."]
pub type DATA_TYPE_CFG = crate::Reg<data_type_cfg::DATA_TYPE_CFG_SPEC>;
#[doc = "pixel data type configuration."]
pub mod data_type_cfg;
#[doc = "frame configuration.\n\nRead-write, reset value `0x011e_01e0`. Fields: [`R`](frame_cfg::R), [`W`](frame_cfg::W)."]
pub type FRAME_CFG = crate::Reg<frame_cfg::FRAME_CFG_SPEC>;
#[doc = "frame configuration."]
pub mod frame_cfg;
#[doc = "data endianness order configuration.\n\nRead-write, reset value `0`. Fields: [`R`](endian_mode::R), [`W`](endian_mode::W)."]
pub type ENDIAN_MODE = crate::Reg<endian_mode::ENDIAN_MODE_SPEC>;
#[doc = "data endianness order configuration."]
pub mod endian_mode;
#[doc = "csi bridge interrupt raw.\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "csi bridge interrupt raw."]
pub mod int_raw;
#[doc = "csi bridge interrupt clr.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "csi bridge interrupt clr."]
pub mod int_clr;
#[doc = "csi bridge interrupt st.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "csi bridge interrupt st."]
pub mod int_st;
#[doc = "csi bridge interrupt enable.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "csi bridge interrupt enable."]
pub mod int_ena;
#[doc = "DMA interval configuration.\n\nRead-write, reset value `0x01`. Fields: [`R`](dma_req_interval::R), [`W`](dma_req_interval::W)."]
pub type DMA_REQ_INTERVAL = crate::Reg<dma_req_interval::DMA_REQ_INTERVAL_SPEC>;
#[doc = "DMA interval configuration."]
pub mod dma_req_interval;
#[doc = "DMA block size configuration.\n\nRead-write, reset value `0x1fff`. Fields: [`R`](dmablk_size::R), [`W`](dmablk_size::W)."]
pub type DMABLK_SIZE = crate::Reg<dmablk_size::DMABLK_SIZE_SPEC>;
#[doc = "DMA block size configuration."]
pub mod dmablk_size;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_cs::R), [`W`](rdn_eco_cs::W)."]
pub type RDN_ECO_CS = crate::Reg<rdn_eco_cs::RDN_ECO_CS_SPEC>;
#[doc = "N/A"]
pub mod rdn_eco_cs;
#[doc = "N/A\n\nRead-write, reset value `0`. Fields: [`R`](rdn_eco_low::R), [`W`](rdn_eco_low::W)."]
pub type RDN_ECO_LOW = crate::Reg<rdn_eco_low::RDN_ECO_LOW_SPEC>;
#[doc = "N/A"]
pub mod rdn_eco_low;
#[doc = "N/A\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](rdn_eco_high::R), [`W`](rdn_eco_high::W)."]
pub type RDN_ECO_HIGH = crate::Reg<rdn_eco_high::RDN_ECO_HIGH_SPEC>;
#[doc = "N/A"]
pub mod rdn_eco_high;
#[doc = "csi host control by csi bridge.\n\nRead-write, reset value `0x03`. Fields: [`R`](host_ctrl::R), [`W`](host_ctrl::W)."]
pub type HOST_CTRL = crate::Reg<host_ctrl::HOST_CTRL_SPEC>;
#[doc = "csi host control by csi bridge."]
pub mod host_ctrl;
#[doc = "csi bridge buffer control.\n\nRead-write, reset value `0x2640`. Fields: [`R`](mem_ctrl::R), [`W`](mem_ctrl::W)."]
pub type MEM_CTRL = crate::Reg<mem_ctrl::MEM_CTRL_SPEC>;
#[doc = "csi bridge buffer control."]
pub mod mem_ctrl;
#[doc = "CSI HOST color mode convert configuration.\n\nRead-write, reset value `0x0803`. Fields: [`R`](host_cm_ctrl::R), [`W`](host_cm_ctrl::W)."]
pub type HOST_CM_CTRL = crate::Reg<host_cm_ctrl::HOST_CM_CTRL_SPEC>;
#[doc = "CSI HOST color mode convert configuration."]
pub mod host_cm_ctrl;
#[doc = "CSI HOST color mode convert configuration.\n\nRead-write, reset value `0`. Fields: [`R`](host_size_ctrl::R), [`W`](host_size_ctrl::W)."]
pub type HOST_SIZE_CTRL = crate::Reg<host_size_ctrl::HOST_SIZE_CTRL_SPEC>;
#[doc = "CSI HOST color mode convert configuration."]
pub mod host_size_ctrl;
