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
    #[doc = "0x00 - Register 0 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data0(self) -> PGM_DATA0 {
        unsafe { <PGM_DATA0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Register 1 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data1(self) -> PGM_DATA1 {
        unsafe { <PGM_DATA1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Register 2 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data2(self) -> PGM_DATA2 {
        unsafe { <PGM_DATA2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Register 3 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data3(self) -> PGM_DATA3 {
        unsafe { <PGM_DATA3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Register 4 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data4(self) -> PGM_DATA4 {
        unsafe { <PGM_DATA4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Register 5 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data5(self) -> PGM_DATA5 {
        unsafe { <PGM_DATA5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Register 6 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data6(self) -> PGM_DATA6 {
        unsafe { <PGM_DATA6>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Register 7 that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data7(self) -> PGM_DATA7 {
        unsafe { <PGM_DATA7>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Register 0 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value0(self) -> PGM_CHECK_VALUE0 {
        unsafe { <PGM_CHECK_VALUE0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Register 1 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value1(self) -> PGM_CHECK_VALUE1 {
        unsafe { <PGM_CHECK_VALUE1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Register 2 that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value2(self) -> PGM_CHECK_VALUE2 {
        unsafe { <PGM_CHECK_VALUE2>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - BLOCK0 data register 0."]
    #[inline(always)]
    pub const fn rd_wr_dis(self) -> RD_WR_DIS {
        unsafe { <RD_WR_DIS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - BLOCK0 data register 1."]
    #[inline(always)]
    pub const fn rd_repeat_data0(self) -> RD_REPEAT_DATA0 {
        unsafe { <RD_REPEAT_DATA0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - BLOCK1 data register 0."]
    #[inline(always)]
    pub const fn rd_blk1_data0(self) -> RD_BLK1_DATA0 {
        unsafe { <RD_BLK1_DATA0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - BLOCK1 data register 1."]
    #[inline(always)]
    pub const fn rd_blk1_data1(self) -> RD_BLK1_DATA1 {
        unsafe { <RD_BLK1_DATA1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - BLOCK1 data register 2."]
    #[inline(always)]
    pub const fn rd_blk1_data2(self) -> RD_BLK1_DATA2 {
        unsafe { <RD_BLK1_DATA2>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Register 0 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data0(self) -> RD_BLK2_DATA0 {
        unsafe { <RD_BLK2_DATA0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Register 1 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data1(self) -> RD_BLK2_DATA1 {
        unsafe { <RD_BLK2_DATA1>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Register 2 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data2(self) -> RD_BLK2_DATA2 {
        unsafe { <RD_BLK2_DATA2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Register 3 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data3(self) -> RD_BLK2_DATA3 {
        unsafe { <RD_BLK2_DATA3>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Register 4 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data4(self) -> RD_BLK2_DATA4 {
        unsafe { <RD_BLK2_DATA4>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Register 5 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data5(self) -> RD_BLK2_DATA5 {
        unsafe { <RD_BLK2_DATA5>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Register 6 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data6(self) -> RD_BLK2_DATA6 {
        unsafe { <RD_BLK2_DATA6>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Register 7 of BLOCK2."]
    #[inline(always)]
    pub const fn rd_blk2_data7(self) -> RD_BLK2_DATA7 {
        unsafe { <RD_BLK2_DATA7>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Register 0 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data0(self) -> RD_BLK3_DATA0 {
        unsafe { <RD_BLK3_DATA0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Register 1 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data1(self) -> RD_BLK3_DATA1 {
        unsafe { <RD_BLK3_DATA1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Register 2 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data2(self) -> RD_BLK3_DATA2 {
        unsafe { <RD_BLK3_DATA2>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Register 3 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data3(self) -> RD_BLK3_DATA3 {
        unsafe { <RD_BLK3_DATA3>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Register 4 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data4(self) -> RD_BLK3_DATA4 {
        unsafe { <RD_BLK3_DATA4>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Register 5 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data5(self) -> RD_BLK3_DATA5 {
        unsafe { <RD_BLK3_DATA5>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Register 6 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data6(self) -> RD_BLK3_DATA6 {
        unsafe { <RD_BLK3_DATA6>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Register 7 of BLOCK3."]
    #[inline(always)]
    pub const fn rd_blk3_data7(self) -> RD_BLK3_DATA7 {
        unsafe { <RD_BLK3_DATA7>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Programming error record register 0 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err(self) -> RD_REPEAT_ERR {
        unsafe { <RD_REPEAT_ERR>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Programming error record register 0 of BLOCK1-10."]
    #[inline(always)]
    pub const fn rd_rs_err(self) -> RD_RS_ERR {
        unsafe { <RD_RS_ERR>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - eFuse clcok configuration register."]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - eFuse operation mode configuraiton register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - eFuse status register."]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - eFuse command register."]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - eFuse raw interrupt register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - eFuse interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0x100 - eFuse interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - eFuse interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Controls the eFuse programming voltage."]
    #[inline(always)]
    pub const fn dac_conf(self) -> DAC_CONF {
        unsafe { <DAC_CONF>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Configures read timing parameters."]
    #[inline(always)]
    pub const fn rd_tim_conf(self) -> RD_TIM_CONF {
        unsafe { <RD_TIM_CONF>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Configurarion register 0 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf0(self) -> WR_TIM_CONF0 {
        unsafe { <WR_TIM_CONF0>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Configurarion register 1 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf1(self) -> WR_TIM_CONF1 {
        unsafe { <WR_TIM_CONF1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Configurarion register 2 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf2(self) -> WR_TIM_CONF2 {
        unsafe { <WR_TIM_CONF2>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x1fc - eFuse version register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Register 0 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data0::R), [`W`](pgm_data0::W)."]
pub type PGM_DATA0 = crate::Reg<pgm_data0::PGM_DATA0_SPEC>;
#[doc = "Register 0 that stores data to be programmed."]
pub mod pgm_data0;
#[doc = "Register 1 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data1::R), [`W`](pgm_data1::W)."]
pub type PGM_DATA1 = crate::Reg<pgm_data1::PGM_DATA1_SPEC>;
#[doc = "Register 1 that stores data to be programmed."]
pub mod pgm_data1;
#[doc = "Register 2 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data2::R), [`W`](pgm_data2::W)."]
pub type PGM_DATA2 = crate::Reg<pgm_data2::PGM_DATA2_SPEC>;
#[doc = "Register 2 that stores data to be programmed."]
pub mod pgm_data2;
#[doc = "Register 3 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data3::R), [`W`](pgm_data3::W)."]
pub type PGM_DATA3 = crate::Reg<pgm_data3::PGM_DATA3_SPEC>;
#[doc = "Register 3 that stores data to be programmed."]
pub mod pgm_data3;
#[doc = "Register 4 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data4::R), [`W`](pgm_data4::W)."]
pub type PGM_DATA4 = crate::Reg<pgm_data4::PGM_DATA4_SPEC>;
#[doc = "Register 4 that stores data to be programmed."]
pub mod pgm_data4;
#[doc = "Register 5 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data5::R), [`W`](pgm_data5::W)."]
pub type PGM_DATA5 = crate::Reg<pgm_data5::PGM_DATA5_SPEC>;
#[doc = "Register 5 that stores data to be programmed."]
pub mod pgm_data5;
#[doc = "Register 6 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data6::R), [`W`](pgm_data6::W)."]
pub type PGM_DATA6 = crate::Reg<pgm_data6::PGM_DATA6_SPEC>;
#[doc = "Register 6 that stores data to be programmed."]
pub mod pgm_data6;
#[doc = "Register 7 that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data7::R), [`W`](pgm_data7::W)."]
pub type PGM_DATA7 = crate::Reg<pgm_data7::PGM_DATA7_SPEC>;
#[doc = "Register 7 that stores data to be programmed."]
pub mod pgm_data7;
#[doc = "Register 0 that stores the RS code to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_check_value0::R), [`W`](pgm_check_value0::W)."]
pub type PGM_CHECK_VALUE0 = crate::Reg<pgm_check_value0::PGM_CHECK_VALUE0_SPEC>;
#[doc = "Register 0 that stores the RS code to be programmed."]
pub mod pgm_check_value0;
#[doc = "Register 1 that stores the RS code to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_check_value1::R), [`W`](pgm_check_value1::W)."]
pub type PGM_CHECK_VALUE1 = crate::Reg<pgm_check_value1::PGM_CHECK_VALUE1_SPEC>;
#[doc = "Register 1 that stores the RS code to be programmed."]
pub mod pgm_check_value1;
#[doc = "Register 2 that stores the RS code to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_check_value2::R), [`W`](pgm_check_value2::W)."]
pub type PGM_CHECK_VALUE2 = crate::Reg<pgm_check_value2::PGM_CHECK_VALUE2_SPEC>;
#[doc = "Register 2 that stores the RS code to be programmed."]
pub mod pgm_check_value2;
#[doc = "BLOCK0 data register 0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_wr_dis::R)."]
pub type RD_WR_DIS = crate::Reg<rd_wr_dis::RD_WR_DIS_SPEC>;
#[doc = "BLOCK0 data register 0."]
pub mod rd_wr_dis;
#[doc = "BLOCK0 data register 1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data0::R)."]
pub type RD_REPEAT_DATA0 = crate::Reg<rd_repeat_data0::RD_REPEAT_DATA0_SPEC>;
#[doc = "BLOCK0 data register 1."]
pub mod rd_repeat_data0;
#[doc = "BLOCK1 data register 0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk1_data0::R)."]
pub type RD_BLK1_DATA0 = crate::Reg<rd_blk1_data0::RD_BLK1_DATA0_SPEC>;
#[doc = "BLOCK1 data register 0."]
pub mod rd_blk1_data0;
#[doc = "BLOCK1 data register 1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk1_data1::R)."]
pub type RD_BLK1_DATA1 = crate::Reg<rd_blk1_data1::RD_BLK1_DATA1_SPEC>;
#[doc = "BLOCK1 data register 1."]
pub mod rd_blk1_data1;
#[doc = "BLOCK1 data register 2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk1_data2::R)."]
pub type RD_BLK1_DATA2 = crate::Reg<rd_blk1_data2::RD_BLK1_DATA2_SPEC>;
#[doc = "BLOCK1 data register 2."]
pub mod rd_blk1_data2;
#[doc = "Register 0 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data0::R)."]
pub type RD_BLK2_DATA0 = crate::Reg<rd_blk2_data0::RD_BLK2_DATA0_SPEC>;
#[doc = "Register 0 of BLOCK2."]
pub mod rd_blk2_data0;
#[doc = "Register 1 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data1::R)."]
pub type RD_BLK2_DATA1 = crate::Reg<rd_blk2_data1::RD_BLK2_DATA1_SPEC>;
#[doc = "Register 1 of BLOCK2."]
pub mod rd_blk2_data1;
#[doc = "Register 2 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data2::R)."]
pub type RD_BLK2_DATA2 = crate::Reg<rd_blk2_data2::RD_BLK2_DATA2_SPEC>;
#[doc = "Register 2 of BLOCK2."]
pub mod rd_blk2_data2;
#[doc = "Register 3 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data3::R)."]
pub type RD_BLK2_DATA3 = crate::Reg<rd_blk2_data3::RD_BLK2_DATA3_SPEC>;
#[doc = "Register 3 of BLOCK2."]
pub mod rd_blk2_data3;
#[doc = "Register 4 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data4::R)."]
pub type RD_BLK2_DATA4 = crate::Reg<rd_blk2_data4::RD_BLK2_DATA4_SPEC>;
#[doc = "Register 4 of BLOCK2."]
pub mod rd_blk2_data4;
#[doc = "Register 5 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data5::R)."]
pub type RD_BLK2_DATA5 = crate::Reg<rd_blk2_data5::RD_BLK2_DATA5_SPEC>;
#[doc = "Register 5 of BLOCK2."]
pub mod rd_blk2_data5;
#[doc = "Register 6 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data6::R)."]
pub type RD_BLK2_DATA6 = crate::Reg<rd_blk2_data6::RD_BLK2_DATA6_SPEC>;
#[doc = "Register 6 of BLOCK2."]
pub mod rd_blk2_data6;
#[doc = "Register 7 of BLOCK2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk2_data7::R)."]
pub type RD_BLK2_DATA7 = crate::Reg<rd_blk2_data7::RD_BLK2_DATA7_SPEC>;
#[doc = "Register 7 of BLOCK2."]
pub mod rd_blk2_data7;
#[doc = "Register 0 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data0::R)."]
pub type RD_BLK3_DATA0 = crate::Reg<rd_blk3_data0::RD_BLK3_DATA0_SPEC>;
#[doc = "Register 0 of BLOCK3."]
pub mod rd_blk3_data0;
#[doc = "Register 1 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data1::R)."]
pub type RD_BLK3_DATA1 = crate::Reg<rd_blk3_data1::RD_BLK3_DATA1_SPEC>;
#[doc = "Register 1 of BLOCK3."]
pub mod rd_blk3_data1;
#[doc = "Register 2 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data2::R)."]
pub type RD_BLK3_DATA2 = crate::Reg<rd_blk3_data2::RD_BLK3_DATA2_SPEC>;
#[doc = "Register 2 of BLOCK3."]
pub mod rd_blk3_data2;
#[doc = "Register 3 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data3::R)."]
pub type RD_BLK3_DATA3 = crate::Reg<rd_blk3_data3::RD_BLK3_DATA3_SPEC>;
#[doc = "Register 3 of BLOCK3."]
pub mod rd_blk3_data3;
#[doc = "Register 4 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data4::R)."]
pub type RD_BLK3_DATA4 = crate::Reg<rd_blk3_data4::RD_BLK3_DATA4_SPEC>;
#[doc = "Register 4 of BLOCK3."]
pub mod rd_blk3_data4;
#[doc = "Register 5 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data5::R)."]
pub type RD_BLK3_DATA5 = crate::Reg<rd_blk3_data5::RD_BLK3_DATA5_SPEC>;
#[doc = "Register 5 of BLOCK3."]
pub mod rd_blk3_data5;
#[doc = "Register 6 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data6::R)."]
pub type RD_BLK3_DATA6 = crate::Reg<rd_blk3_data6::RD_BLK3_DATA6_SPEC>;
#[doc = "Register 6 of BLOCK3."]
pub mod rd_blk3_data6;
#[doc = "Register 7 of BLOCK3.\n\nRead-only, reset value `0`. Fields: [`R`](rd_blk3_data7::R)."]
pub type RD_BLK3_DATA7 = crate::Reg<rd_blk3_data7::RD_BLK3_DATA7_SPEC>;
#[doc = "Register 7 of BLOCK3."]
pub mod rd_blk3_data7;
#[doc = "Programming error record register 0 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err::R)."]
pub type RD_REPEAT_ERR = crate::Reg<rd_repeat_err::RD_REPEAT_ERR_SPEC>;
#[doc = "Programming error record register 0 of BLOCK0."]
pub mod rd_repeat_err;
#[doc = "Programming error record register 0 of BLOCK1-10.\n\nRead-only, reset value `0`. Fields: [`R`](rd_rs_err::R)."]
pub type RD_RS_ERR = crate::Reg<rd_rs_err::RD_RS_ERR_SPEC>;
#[doc = "Programming error record register 0 of BLOCK1-10."]
pub mod rd_rs_err;
#[doc = "eFuse clcok configuration register.\n\nRead-write, reset value `0x02`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "eFuse clcok configuration register."]
pub mod clk;
#[doc = "eFuse operation mode configuraiton register\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "eFuse operation mode configuraiton register"]
pub mod conf;
#[doc = "eFuse status register.\n\nRead-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = "eFuse status register."]
pub mod status;
#[doc = "eFuse command register.\n\nRead-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = "eFuse command register."]
pub mod cmd;
#[doc = "eFuse raw interrupt register.\n\nRead-write, reset value `0`. Fields: [`R`](int_raw::R), [`W`](int_raw::W)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = "eFuse raw interrupt register."]
pub mod int_raw;
#[doc = "eFuse interrupt status register.\n\nRead-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = "eFuse interrupt status register."]
pub mod int_st;
#[doc = "eFuse interrupt enable register.\n\nRead-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = "eFuse interrupt enable register."]
pub mod int_ena;
#[doc = "eFuse interrupt clear register.\n\nWrite-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = "eFuse interrupt clear register."]
pub mod int_clr;
#[doc = "Controls the eFuse programming voltage.\n\nRead-write, reset value `0x0001_fe1c`. Fields: [`R`](dac_conf::R), [`W`](dac_conf::W)."]
pub type DAC_CONF = crate::Reg<dac_conf::DAC_CONF_SPEC>;
#[doc = "Controls the eFuse programming voltage."]
pub mod dac_conf;
#[doc = "Configures read timing parameters.\n\nRead-write, reset value `0x1201_0201`. Fields: [`R`](rd_tim_conf::R), [`W`](rd_tim_conf::W)."]
pub type RD_TIM_CONF = crate::Reg<rd_tim_conf::RD_TIM_CONF_SPEC>;
#[doc = "Configures read timing parameters."]
pub mod rd_tim_conf;
#[doc = "Configurarion register 0 of eFuse programming timing parameters.\n\nRead-write, reset value `0x00c8_0101`. Fields: [`R`](wr_tim_conf0::R), [`W`](wr_tim_conf0::W)."]
pub type WR_TIM_CONF0 = crate::Reg<wr_tim_conf0::WR_TIM_CONF0_SPEC>;
#[doc = "Configurarion register 0 of eFuse programming timing parameters."]
pub mod wr_tim_conf0;
#[doc = "Configurarion register 1 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0030_0001`. Fields: [`R`](wr_tim_conf1::R), [`W`](wr_tim_conf1::W)."]
pub type WR_TIM_CONF1 = crate::Reg<wr_tim_conf1::WR_TIM_CONF1_SPEC>;
#[doc = "Configurarion register 1 of eFuse programming timing parameters."]
pub mod wr_tim_conf1;
#[doc = "Configurarion register 2 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0190`. Fields: [`R`](wr_tim_conf2::R), [`W`](wr_tim_conf2::W)."]
pub type WR_TIM_CONF2 = crate::Reg<wr_tim_conf2::WR_TIM_CONF2_SPEC>;
#[doc = "Configurarion register 2 of eFuse programming timing parameters."]
pub mod wr_tim_conf2;
pub use crate::apb_ctrl::{date, DATE};
