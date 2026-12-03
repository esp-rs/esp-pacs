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
    #[doc = "0x00 - I2S VAD Configure register"]
    #[inline(always)]
    pub const fn vad_conf(self) -> VAD_CONF {
        unsafe { <VAD_CONF>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - I2S VAD Result register"]
    #[inline(always)]
    pub const fn vad_result(self) -> VAD_RESULT {
        unsafe { <VAD_RESULT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn rx_mem_conf(self) -> RX_MEM_CONF {
        unsafe { <RX_MEM_CONF>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - I2S interrupt raw register, valid in level."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - I2S interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - I2S interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - I2S interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x20 - I2S RX configure register"]
    #[inline(always)]
    pub const fn rx_conf(self) -> RX_CONF {
        unsafe { <RX_CONF>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x28 - I2S RX configure register 1"]
    #[inline(always)]
    pub const fn rx_conf1(self) -> RX_CONF1 {
        unsafe { <RX_CONF1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x50 - I2S TX TDM mode control register"]
    #[inline(always)]
    pub const fn rx_tdm_ctrl(self) -> RX_TDM_CTRL {
        unsafe { <RX_TDM_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x58 - I2S RX timing control register"]
    #[inline(always)]
    pub const fn rx_timing(self) -> RX_TIMING {
        unsafe { <RX_TIMING>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x60 - I2S HUNG configure register."]
    #[inline(always)]
    pub const fn lc_hung_conf(self) -> LC_HUNG_CONF {
        unsafe { <LC_HUNG_CONF>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - I2S RX data number control register."]
    #[inline(always)]
    pub const fn rxeof_num(self) -> RXEOF_NUM {
        unsafe { <RXEOF_NUM>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - I2S signal data register"]
    #[inline(always)]
    pub const fn conf_sigle_data(self) -> CONF_SIGLE_DATA {
        unsafe { <CONF_SIGLE_DATA>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70 - I2S RX configure register"]
    #[inline(always)]
    pub const fn rx_pdm_conf(self) -> RX_PDM_CONF {
        unsafe { <RX_PDM_CONF>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - I2S ECO register"]
    #[inline(always)]
    pub const fn eco_low(self) -> ECO_LOW {
        unsafe { <ECO_LOW>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - I2S ECO register"]
    #[inline(always)]
    pub const fn eco_high(self) -> ECO_HIGH {
        unsafe { <ECO_HIGH>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - I2S ECO register"]
    #[inline(always)]
    pub const fn eco_conf(self) -> ECO_CONF {
        unsafe { <ECO_CONF>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param0(self) -> VAD_PARAM0 {
        unsafe { <VAD_PARAM0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param1(self) -> VAD_PARAM1 {
        unsafe { <VAD_PARAM1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param2(self) -> VAD_PARAM2 {
        unsafe { <VAD_PARAM2>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param3(self) -> VAD_PARAM3 {
        unsafe { <VAD_PARAM3>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param4(self) -> VAD_PARAM4 {
        unsafe { <VAD_PARAM4>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param5(self) -> VAD_PARAM5 {
        unsafe { <VAD_PARAM5>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param6(self) -> VAD_PARAM6 {
        unsafe { <VAD_PARAM6>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param7(self) -> VAD_PARAM7 {
        unsafe { <VAD_PARAM7>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - I2S VAD Parameter register"]
    #[inline(always)]
    pub const fn vad_param8(self) -> VAD_PARAM8 {
        unsafe { <VAD_PARAM8>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xb0 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob0(self) -> VAD_OB0 {
        unsafe { <VAD_OB0>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob1(self) -> VAD_OB1 {
        unsafe { <VAD_OB1>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob2(self) -> VAD_OB2 {
        unsafe { <VAD_OB2>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob3(self) -> VAD_OB3 {
        unsafe { <VAD_OB3>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob4(self) -> VAD_OB4 {
        unsafe { <VAD_OB4>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob5(self) -> VAD_OB5 {
        unsafe { <VAD_OB5>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob6(self) -> VAD_OB6 {
        unsafe { <VAD_OB6>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob7(self) -> VAD_OB7 {
        unsafe { <VAD_OB7>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - I2S VAD Observe register"]
    #[inline(always)]
    pub const fn vad_ob8(self) -> VAD_OB8 {
        unsafe { <VAD_OB8>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xf8 - Clock gate register"]
    #[inline(always)]
    pub const fn clk_gate(self) -> CLK_GATE {
        unsafe { <CLK_GATE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Version control register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "I2S VAD Configure register\n\nRead-write, reset value `0`. Fields: [`R`](vad_conf::R), [`W`](vad_conf::W)."]
pub type VAD_CONF = crate::Reg<vad_conf::VAD_CONF_SPEC>;
#[doc = "I2S VAD Configure register"]
pub mod vad_conf;
#[doc = "I2S VAD Result register\n\nRead-only, reset value `0`. Fields: [`R`](vad_result::R)."]
pub type VAD_RESULT = crate::Reg<vad_result::VAD_RESULT_SPEC>;
#[doc = "I2S VAD Result register"]
pub mod vad_result;
#[doc = "I2S VAD Observe register\n\nRead-write, reset value `0x7e00`. Fields: [`R`](rx_mem_conf::R), [`W`](rx_mem_conf::W)."]
pub type RX_MEM_CONF = crate::Reg<rx_mem_conf::RX_MEM_CONF_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod rx_mem_conf;
#[doc = "I2S interrupt raw register, valid in level.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "I2S interrupt raw register, valid in level."]
pub mod int_raw;
#[doc = "I2S interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "I2S interrupt status register."]
pub mod int_st;
#[doc = "I2S interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "I2S interrupt enable register."]
pub mod int_ena;
#[doc = "I2S interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "I2S interrupt clear register."]
pub mod int_clr;
#[doc = "I2S RX configure register\n\nRead-write, reset value `0x9600`. Fields: [`R`](rx_conf::R), [`W`](rx_conf::W)."]
pub type RX_CONF = crate::Reg<rx_conf::RX_CONF_SPEC>;
#[doc = "I2S RX configure register"]
pub mod rx_conf;
#[doc = "I2S RX configure register 1\n\nRead-write, reset value `0x2f3d_e300`. Fields: [`R`](rx_conf1::R), [`W`](rx_conf1::W)."]
pub type RX_CONF1 = crate::Reg<rx_conf1::RX_CONF1_SPEC>;
#[doc = "I2S RX configure register 1"]
pub mod rx_conf1;
#[doc = "I2S TX TDM mode control register\n\nRead-write, reset value `0x03`. Fields: [`R`](rx_tdm_ctrl::R), [`W`](rx_tdm_ctrl::W)."]
pub type RX_TDM_CTRL = crate::Reg<rx_tdm_ctrl::RX_TDM_CTRL_SPEC>;
#[doc = "I2S TX TDM mode control register"]
pub mod rx_tdm_ctrl;
#[doc = "I2S RX timing control register\n\nRead-write, reset value `0`. Fields: [`R`](rx_timing::R), [`W`](rx_timing::W)."]
pub type RX_TIMING = crate::Reg<rx_timing::RX_TIMING_SPEC>;
#[doc = "I2S RX timing control register"]
pub mod rx_timing;
#[doc = "I2S HUNG configure register.\n\nRead-write, reset value `0x0810`. Fields: [`R`](lc_hung_conf::R), [`W`](lc_hung_conf::W)."]
pub type LC_HUNG_CONF = crate::Reg<lc_hung_conf::LC_HUNG_CONF_SPEC>;
#[doc = "I2S HUNG configure register."]
pub mod lc_hung_conf;
#[doc = "I2S RX data number control register.\n\nRead-write, reset value `0x40`. Fields: [`R`](rxeof_num::R), [`W`](rxeof_num::W)."]
pub type RXEOF_NUM = crate::Reg<rxeof_num::RXEOF_NUM_SPEC>;
#[doc = "I2S RX data number control register."]
pub mod rxeof_num;
#[doc = "I2S signal data register\n\nRead-write, reset value `0`. Fields: [`R`](conf_sigle_data::R), [`W`](conf_sigle_data::W)."]
pub type CONF_SIGLE_DATA = crate::Reg<conf_sigle_data::CONF_SIGLE_DATA_SPEC>;
#[doc = "I2S signal data register"]
pub mod conf_sigle_data;
#[doc = "I2S RX configure register\n\nRead-write, reset value `0xf820_0000`. Fields: [`R`](rx_pdm_conf::R), [`W`](rx_pdm_conf::W)."]
pub type RX_PDM_CONF = crate::Reg<rx_pdm_conf::RX_PDM_CONF_SPEC>;
#[doc = "I2S RX configure register"]
pub mod rx_pdm_conf;
#[doc = "I2S ECO register\n\nRead-write, reset value `0`. Fields: [`R`](eco_low::R), [`W`](eco_low::W)."]
pub type ECO_LOW = crate::Reg<eco_low::ECO_LOW_SPEC>;
#[doc = "I2S ECO register"]
pub mod eco_low;
#[doc = "I2S ECO register\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](eco_high::R), [`W`](eco_high::W)."]
pub type ECO_HIGH = crate::Reg<eco_high::ECO_HIGH_SPEC>;
#[doc = "I2S ECO register"]
pub mod eco_high;
#[doc = "I2S ECO register\n\nRead-write, reset value `0`. Fields: [`R`](eco_conf::R), [`W`](eco_conf::W)."]
pub type ECO_CONF = crate::Reg<eco_conf::ECO_CONF_SPEC>;
#[doc = "I2S ECO register"]
pub mod eco_conf;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x00c8_1388`. Fields: [`R`](vad_param0::R), [`W`](vad_param0::W)."]
pub type VAD_PARAM0 = crate::Reg<vad_param0::VAD_PARAM0_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param0;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x281e_1e43`. Fields: [`R`](vad_param1::R), [`W`](vad_param1::W)."]
pub type VAD_PARAM1 = crate::Reg<vad_param1::VAD_PARAM1_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param1;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x7eb8_6666`. Fields: [`R`](vad_param2::R), [`W`](vad_param2::W)."]
pub type VAD_PARAM2 = crate::Reg<vad_param2::VAD_PARAM2_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param2;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x7d71_7fdf`. Fields: [`R`](vad_param3::R), [`W`](vad_param3::W)."]
pub type VAD_PARAM3 = crate::Reg<vad_param3::VAD_PARAM3_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param3;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x799a_6666`. Fields: [`R`](vad_param4::R), [`W`](vad_param4::W)."]
pub type VAD_PARAM4 = crate::Reg<vad_param4::VAD_PARAM4_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param4;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x7c28_7d71`. Fields: [`R`](vad_param5::R), [`W`](vad_param5::W)."]
pub type VAD_PARAM5 = crate::Reg<vad_param5::VAD_PARAM5_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param5;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0xb400_7d00`. Fields: [`R`](vad_param6::R), [`W`](vad_param6::W)."]
pub type VAD_PARAM6 = crate::Reg<vad_param6::VAD_PARAM6_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param6;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x0148_7eb8`. Fields: [`R`](vad_param7::R), [`W`](vad_param7::W)."]
pub type VAD_PARAM7 = crate::Reg<vad_param7::VAD_PARAM7_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param7;
#[doc = "I2S VAD Parameter register\n\nRead-write, reset value `0x2000_5040`. Fields: [`R`](vad_param8::R), [`W`](vad_param8::W)."]
pub type VAD_PARAM8 = crate::Reg<vad_param8::VAD_PARAM8_SPEC>;
#[doc = "I2S VAD Parameter register"]
pub mod vad_param8;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob0::R)."]
pub type VAD_OB0 = crate::Reg<vad_ob0::VAD_OB0_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob0;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob1::R)."]
pub type VAD_OB1 = crate::Reg<vad_ob1::VAD_OB1_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob1;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob2::R)."]
pub type VAD_OB2 = crate::Reg<vad_ob2::VAD_OB2_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob2;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob3::R)."]
pub type VAD_OB3 = crate::Reg<vad_ob3::VAD_OB3_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob3;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob4::R)."]
pub type VAD_OB4 = crate::Reg<vad_ob4::VAD_OB4_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob4;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob5::R)."]
pub type VAD_OB5 = crate::Reg<vad_ob5::VAD_OB5_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob5;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob6::R)."]
pub type VAD_OB6 = crate::Reg<vad_ob6::VAD_OB6_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob6;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob7::R)."]
pub type VAD_OB7 = crate::Reg<vad_ob7::VAD_OB7_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob7;
#[doc = "I2S VAD Observe register\n\nRead-only, reset value `0`. Fields: [`R`](vad_ob8::R)."]
pub type VAD_OB8 = crate::Reg<vad_ob8::VAD_OB8_SPEC>;
#[doc = "I2S VAD Observe register"]
pub mod vad_ob8;
#[doc = "Clock gate register\n\nRead-write, reset value `0x0a`. Fields: [`R`](clk_gate::R), [`W`](clk_gate::W)."]
pub type CLK_GATE = crate::Reg<clk_gate::CLK_GATE_SPEC>;
#[doc = "Clock gate register"]
pub mod clk_gate;
#[doc = "Version control register\n\nRead-write, reset value `0x0230_5040`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "Version control register"]
pub mod date;
