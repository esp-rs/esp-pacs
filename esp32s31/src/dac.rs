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
    #[doc = "0x00 - configure dac pad register"]
    #[inline(always)]
    pub const fn pad_cfg(self) -> PAD_CFG {
        unsafe { <PAD_CFG>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - DAC CALI result register"]
    #[inline(always)]
    pub const fn cali_result(self) -> CALI_RESULT {
        unsafe { <CALI_RESULT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - dac cfg register"]
    #[inline(always)]
    pub const fn pdma_cfg(self) -> PDMA_CFG {
        unsafe { <PDMA_CFG>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - PDMA path timer register"]
    #[inline(always)]
    pub const fn pdma_timer_cfg(self) -> PDMA_TIMER_CFG {
        unsafe { <PDMA_TIMER_CFG>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - dac DATA OUTPUT cfg register"]
    #[inline(always)]
    pub const fn data_output_cfg(self) -> DATA_OUTPUT_CFG {
        unsafe { <DATA_OUTPUT_CFG>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - dac rstn register"]
    #[inline(always)]
    pub const fn sintx_cfg(self) -> SINTX_CFG {
        unsafe { <SINTX_CFG>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - SINTX path timer register"]
    #[inline(always)]
    pub const fn sintx_timer_cfg(self) -> SINTX_TIMER_CFG {
        unsafe { <SINTX_TIMER_CFG>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - dac output register for sintx path"]
    #[inline(always)]
    pub const fn sintx_data(self) -> SINTX_DATA {
        unsafe { <SINTX_DATA>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - cali algorithm register for DAC"]
    #[inline(always)]
    pub const fn cali(self) -> CALI {
        unsafe { <CALI>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - cali sample phase duration register"]
    #[inline(always)]
    pub const fn sample_wait_cfg(self) -> SAMPLE_WAIT_CFG {
        unsafe { <SAMPLE_WAIT_CFG>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - cali hold phase duration register"]
    #[inline(always)]
    pub const fn hold_wait_cfg(self) -> HOLD_WAIT_CFG {
        unsafe { <HOLD_WAIT_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - cali refresh phase duration register"]
    #[inline(always)]
    pub const fn refresh_wait_cfg(self) -> REFRESH_WAIT_CFG {
        unsafe { <REFRESH_WAIT_CFG>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - need_des"]
    #[inline(always)]
    pub const fn pdma_int_raw(self) -> PDMA_INT_RAW {
        unsafe { <PDMA_INT_RAW>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - need_des"]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - need_des"]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - need_des"]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x3fc - need_des"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
}
#[doc = "configure dac pad register\n\nRead-write, reset value `0x4000`. Fields: [`R`](pad_cfg::R), [`W`](pad_cfg::W)."]
pub type PAD_CFG = crate::Reg<pad_cfg::PAD_CFG_SPEC>;
#[doc = "configure dac pad register"]
pub mod pad_cfg;
#[doc = "DAC CALI result register\n\nRead-write, reset value `0`. Fields: [`R`](cali_result::R), [`W`](cali_result::W)."]
pub type CALI_RESULT = crate::Reg<cali_result::CALI_RESULT_SPEC>;
#[doc = "DAC CALI result register"]
pub mod cali_result;
#[doc = "dac cfg register\n\nRead-write, reset value `0`. Fields: [`R`](pdma_cfg::R), [`W`](pdma_cfg::W)."]
pub type PDMA_CFG = crate::Reg<pdma_cfg::PDMA_CFG_SPEC>;
#[doc = "dac cfg register"]
pub mod pdma_cfg;
#[doc = "PDMA path timer register\n\nRead-write, reset value `0x04`. Fields: [`R`](pdma_timer_cfg::R), [`W`](pdma_timer_cfg::W)."]
pub type PDMA_TIMER_CFG = crate::Reg<pdma_timer_cfg::PDMA_TIMER_CFG_SPEC>;
#[doc = "PDMA path timer register"]
pub mod pdma_timer_cfg;
#[doc = "dac DATA OUTPUT cfg register\n\nRead-write, reset value `0`. Fields: [`R`](data_output_cfg::R), [`W`](data_output_cfg::W)."]
pub type DATA_OUTPUT_CFG = crate::Reg<data_output_cfg::DATA_OUTPUT_CFG_SPEC>;
#[doc = "dac DATA OUTPUT cfg register"]
pub mod data_output_cfg;
#[doc = "dac rstn register\n\nRead-write, reset value `0x02`. Fields: [`R`](sintx_cfg::R), [`W`](sintx_cfg::W)."]
pub type SINTX_CFG = crate::Reg<sintx_cfg::SINTX_CFG_SPEC>;
#[doc = "dac rstn register"]
pub mod sintx_cfg;
#[doc = "SINTX path timer register\n\nRead-write, reset value `0x04`. Fields: [`R`](sintx_timer_cfg::R), [`W`](sintx_timer_cfg::W)."]
pub type SINTX_TIMER_CFG = crate::Reg<sintx_timer_cfg::SINTX_TIMER_CFG_SPEC>;
#[doc = "SINTX path timer register"]
pub mod sintx_timer_cfg;
#[doc = "dac output register for sintx path\n\nRead-write, reset value `0`. Fields: [`R`](sintx_data::R), [`W`](sintx_data::W)."]
pub type SINTX_DATA = crate::Reg<sintx_data::SINTX_DATA_SPEC>;
#[doc = "dac output register for sintx path"]
pub mod sintx_data;
#[doc = "cali algorithm register for DAC\n\nRead-only, reset value `0`. Fields: [`R`](cali::R)."]
pub type CALI = crate::Reg<cali::CALI_SPEC>;
#[doc = "cali algorithm register for DAC"]
pub mod cali;
#[doc = "cali sample phase duration register\n\nRead-write, reset value `0x0276_0276`. Fields: [`R`](sample_wait_cfg::R), [`W`](sample_wait_cfg::W)."]
pub type SAMPLE_WAIT_CFG = crate::Reg<sample_wait_cfg::SAMPLE_WAIT_CFG_SPEC>;
#[doc = "cali sample phase duration register"]
pub mod sample_wait_cfg;
#[doc = "cali hold phase duration register\n\nRead-write, reset value `0x003d_003d`. Fields: [`R`](hold_wait_cfg::R), [`W`](hold_wait_cfg::W)."]
pub type HOLD_WAIT_CFG = crate::Reg<hold_wait_cfg::HOLD_WAIT_CFG_SPEC>;
#[doc = "cali hold phase duration register"]
pub mod hold_wait_cfg;
#[doc = "cali refresh phase duration register\n\nRead-write, reset value `0x0008_0008`. Fields: [`R`](refresh_wait_cfg::R), [`W`](refresh_wait_cfg::W)."]
pub type REFRESH_WAIT_CFG = crate::Reg<refresh_wait_cfg::REFRESH_WAIT_CFG_SPEC>;
#[doc = "cali refresh phase duration register"]
pub mod refresh_wait_cfg;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](pdma_int_raw::R), [`W`](pdma_int_raw::W)."]
pub type PDMA_INT_RAW = crate::Reg<pdma_int_raw::PDMA_INT_RAW_SPEC>;
#[doc = "need_des"]
pub mod pdma_int_raw;
#[doc = "need_des\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "need_des"]
pub mod int_st;
#[doc = "need_des\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "need_des"]
pub mod int_ena;
#[doc = "need_des\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "need_des"]
pub mod int_clr;
#[doc = "need_des\n\nRead-write, reset value `0x0025_0619`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "need_des"]
pub mod date;
