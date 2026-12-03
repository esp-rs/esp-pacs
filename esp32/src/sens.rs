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
    pub const fn sar_read_ctrl(self) -> SAR_READ_CTRL {
        unsafe { <SAR_READ_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn sar_read_status1(self) -> SAR_READ_STATUS1 {
        unsafe { <SAR_READ_STATUS1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn sar_meas_wait1(self) -> SAR_MEAS_WAIT1 {
        unsafe { <SAR_MEAS_WAIT1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn sar_meas_wait2(self) -> SAR_MEAS_WAIT2 {
        unsafe { <SAR_MEAS_WAIT2>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn sar_meas_ctrl(self) -> SAR_MEAS_CTRL {
        unsafe { <SAR_MEAS_CTRL>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn sar_read_status2(self) -> SAR_READ_STATUS2 {
        unsafe { <SAR_READ_STATUS2>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn ulp_cp_sleep_cyc0(self) -> ULP_CP_SLEEP_CYC0 {
        unsafe { <ULP_CP_SLEEP_CYC0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn ulp_cp_sleep_cyc1(self) -> ULP_CP_SLEEP_CYC1 {
        unsafe { <ULP_CP_SLEEP_CYC1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn ulp_cp_sleep_cyc2(self) -> ULP_CP_SLEEP_CYC2 {
        unsafe { <ULP_CP_SLEEP_CYC2>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn ulp_cp_sleep_cyc3(self) -> ULP_CP_SLEEP_CYC3 {
        unsafe { <ULP_CP_SLEEP_CYC3>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn ulp_cp_sleep_cyc4(self) -> ULP_CP_SLEEP_CYC4 {
        unsafe { <ULP_CP_SLEEP_CYC4>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn sar_start_force(self) -> SAR_START_FORCE {
        unsafe { <SAR_START_FORCE>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn sar_mem_wr_ctrl(self) -> SAR_MEM_WR_CTRL {
        unsafe { <SAR_MEM_WR_CTRL>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn sar_atten1(self) -> SAR_ATTEN1 {
        unsafe { <SAR_ATTEN1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn sar_atten2(self) -> SAR_ATTEN2 {
        unsafe { <SAR_ATTEN2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn sar_slave_addr1(self) -> SAR_SLAVE_ADDR1 {
        unsafe { <SAR_SLAVE_ADDR1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn sar_slave_addr2(self) -> SAR_SLAVE_ADDR2 {
        unsafe { <SAR_SLAVE_ADDR2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn sar_slave_addr3(self) -> SAR_SLAVE_ADDR3 {
        unsafe { <SAR_SLAVE_ADDR3>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn sar_slave_addr4(self) -> SAR_SLAVE_ADDR4 {
        unsafe { <SAR_SLAVE_ADDR4>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn sar_tsens_ctrl(self) -> SAR_TSENS_CTRL {
        unsafe { <SAR_TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn sar_i2c_ctrl(self) -> SAR_I2C_CTRL {
        unsafe { <SAR_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn sar_meas_start1(self) -> SAR_MEAS_START1 {
        unsafe { <SAR_MEAS_START1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn sar_touch_ctrl1(self) -> SAR_TOUCH_CTRL1 {
        unsafe { <SAR_TOUCH_CTRL1>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c..0x70 - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_THRES1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_thres(self, n: usize) -> SAR_TOUCH_THRES {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <SAR_TOUCH_THRES>::from_ptr(self.ptr.wrapping_add(92 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x70 - "]
    #[inline(always)]
    pub fn sar_touch_thres_iter(self) -> crate::ArrayIter<SAR_TOUCH_THRES> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 4, 5) }
    }
    #[doc = "0x70..0x84 - "]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_OUT1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_out(self, n: usize) -> SAR_TOUCH_OUT {
        #[allow(clippy::no_effect)]
        [(); 5][n];
        unsafe { <SAR_TOUCH_OUT>::from_ptr(self.ptr.wrapping_add(112 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x70..0x84 - "]
    #[inline(always)]
    pub fn sar_touch_out_iter(self) -> crate::ArrayIter<SAR_TOUCH_OUT> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(112), 4, 5) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn sar_touch_ctrl2(self) -> SAR_TOUCH_CTRL2 {
        unsafe { <SAR_TOUCH_CTRL2>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn sar_touch_enable(self) -> SAR_TOUCH_ENABLE {
        unsafe { <SAR_TOUCH_ENABLE>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn sar_read_ctrl2(self) -> SAR_READ_CTRL2 {
        unsafe { <SAR_READ_CTRL2>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn sar_meas_start2(self) -> SAR_MEAS_START2 {
        unsafe { <SAR_MEAS_START2>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn sar_dac_ctrl1(self) -> SAR_DAC_CTRL1 {
        unsafe { <SAR_DAC_CTRL1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn sar_dac_ctrl2(self) -> SAR_DAC_CTRL2 {
        unsafe { <SAR_DAC_CTRL2>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn sar_meas_ctrl2(self) -> SAR_MEAS_CTRL2 {
        unsafe { <SAR_MEAS_CTRL2>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn sar_nouse(self) -> SAR_NOUSE {
        unsafe { <SAR_NOUSE>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn sardate(self) -> SARDATE {
        unsafe { <SARDATE>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
}
#[doc = "Read-write, reset value `0x0007_0902`. Fields: [`R`](sar_read_ctrl::R), [`W`](sar_read_ctrl::W)."]
pub type SAR_READ_CTRL = crate::Reg<sar_read_ctrl::SAR_READ_CTRL_SPEC>;
#[doc = ""]
pub mod sar_read_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sar_read_status1::R)."]
pub type SAR_READ_STATUS1 = crate::Reg<sar_read_status1::SAR_READ_STATUS1_SPEC>;
#[doc = ""]
pub mod sar_read_status1;
#[doc = "Read-write, reset value `0x000a_000a`. Fields: [`R`](sar_meas_wait1::R), [`W`](sar_meas_wait1::W)."]
pub type SAR_MEAS_WAIT1 = crate::Reg<sar_meas_wait1::SAR_MEAS_WAIT1_SPEC>;
#[doc = ""]
pub mod sar_meas_wait1;
#[doc = "Read-write, reset value `0x0020_000a`. Fields: [`R`](sar_meas_wait2::R), [`W`](sar_meas_wait2::W)."]
pub type SAR_MEAS_WAIT2 = crate::Reg<sar_meas_wait2::SAR_MEAS_WAIT2_SPEC>;
#[doc = ""]
pub mod sar_meas_wait2;
#[doc = "Read-write, reset value `0x0707_338f`. Fields: [`R`](sar_meas_ctrl::R), [`W`](sar_meas_ctrl::W)."]
pub type SAR_MEAS_CTRL = crate::Reg<sar_meas_ctrl::SAR_MEAS_CTRL_SPEC>;
#[doc = ""]
pub mod sar_meas_ctrl;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sar_read_status2::R)."]
pub type SAR_READ_STATUS2 = crate::Reg<sar_read_status2::SAR_READ_STATUS2_SPEC>;
#[doc = ""]
pub mod sar_read_status2;
#[doc = "Read-write, reset value `0xc8`. Fields: [`R`](ulp_cp_sleep_cyc0::R), [`W`](ulp_cp_sleep_cyc0::W)."]
pub type ULP_CP_SLEEP_CYC0 = crate::Reg<ulp_cp_sleep_cyc0::ULP_CP_SLEEP_CYC0_SPEC>;
#[doc = ""]
pub mod ulp_cp_sleep_cyc0;
#[doc = "Read-write, reset value `0x64`. Fields: [`R`](ulp_cp_sleep_cyc1::R), [`W`](ulp_cp_sleep_cyc1::W)."]
pub type ULP_CP_SLEEP_CYC1 = crate::Reg<ulp_cp_sleep_cyc1::ULP_CP_SLEEP_CYC1_SPEC>;
#[doc = ""]
pub mod ulp_cp_sleep_cyc1;
#[doc = "Read-write, reset value `0x32`. Fields: [`R`](ulp_cp_sleep_cyc2::R), [`W`](ulp_cp_sleep_cyc2::W)."]
pub type ULP_CP_SLEEP_CYC2 = crate::Reg<ulp_cp_sleep_cyc2::ULP_CP_SLEEP_CYC2_SPEC>;
#[doc = ""]
pub mod ulp_cp_sleep_cyc2;
#[doc = "Read-write, reset value `0x28`. Fields: [`R`](ulp_cp_sleep_cyc3::R), [`W`](ulp_cp_sleep_cyc3::W)."]
pub type ULP_CP_SLEEP_CYC3 = crate::Reg<ulp_cp_sleep_cyc3::ULP_CP_SLEEP_CYC3_SPEC>;
#[doc = ""]
pub mod ulp_cp_sleep_cyc3;
#[doc = "Read-write, reset value `0x14`. Fields: [`R`](ulp_cp_sleep_cyc4::R), [`W`](ulp_cp_sleep_cyc4::W)."]
pub type ULP_CP_SLEEP_CYC4 = crate::Reg<ulp_cp_sleep_cyc4::ULP_CP_SLEEP_CYC4_SPEC>;
#[doc = ""]
pub mod ulp_cp_sleep_cyc4;
#[doc = "Read-write, reset value `0x0f`. Fields: [`R`](sar_start_force::R), [`W`](sar_start_force::W)."]
pub type SAR_START_FORCE = crate::Reg<sar_start_force::SAR_START_FORCE_SPEC>;
#[doc = ""]
pub mod sar_start_force;
#[doc = "Read-write, reset value `0x0010_0200`. Fields: [`R`](sar_mem_wr_ctrl::R), [`W`](sar_mem_wr_ctrl::W)."]
pub type SAR_MEM_WR_CTRL = crate::Reg<sar_mem_wr_ctrl::SAR_MEM_WR_CTRL_SPEC>;
#[doc = ""]
pub mod sar_mem_wr_ctrl;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten1::R), [`W`](sar_atten1::W)."]
pub type SAR_ATTEN1 = crate::Reg<sar_atten1::SAR_ATTEN1_SPEC>;
#[doc = ""]
pub mod sar_atten1;
#[doc = "Read-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten2::R), [`W`](sar_atten2::W)."]
pub type SAR_ATTEN2 = crate::Reg<sar_atten2::SAR_ATTEN2_SPEC>;
#[doc = ""]
pub mod sar_atten2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_slave_addr1::R), [`W`](sar_slave_addr1::W)."]
pub type SAR_SLAVE_ADDR1 = crate::Reg<sar_slave_addr1::SAR_SLAVE_ADDR1_SPEC>;
#[doc = ""]
pub mod sar_slave_addr1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_slave_addr2::R), [`W`](sar_slave_addr2::W)."]
pub type SAR_SLAVE_ADDR2 = crate::Reg<sar_slave_addr2::SAR_SLAVE_ADDR2_SPEC>;
#[doc = ""]
pub mod sar_slave_addr2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_slave_addr3::R), [`W`](sar_slave_addr3::W)."]
pub type SAR_SLAVE_ADDR3 = crate::Reg<sar_slave_addr3::SAR_SLAVE_ADDR3_SPEC>;
#[doc = ""]
pub mod sar_slave_addr3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_slave_addr4::R), [`W`](sar_slave_addr4::W)."]
pub type SAR_SLAVE_ADDR4 = crate::Reg<sar_slave_addr4::SAR_SLAVE_ADDR4_SPEC>;
#[doc = ""]
pub mod sar_slave_addr4;
#[doc = "Read-write, reset value `0x0006_6002`. Fields: [`R`](sar_tsens_ctrl::R), [`W`](sar_tsens_ctrl::W)."]
pub type SAR_TSENS_CTRL = crate::Reg<sar_tsens_ctrl::SAR_TSENS_CTRL_SPEC>;
#[doc = ""]
pub mod sar_tsens_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_i2c_ctrl::R), [`W`](sar_i2c_ctrl::W)."]
pub type SAR_I2C_CTRL = crate::Reg<sar_i2c_ctrl::SAR_I2C_CTRL_SPEC>;
#[doc = ""]
pub mod sar_i2c_ctrl;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_meas_start1::R), [`W`](sar_meas_start1::W)."]
pub type SAR_MEAS_START1 = crate::Reg<sar_meas_start1::SAR_MEAS_START1_SPEC>;
#[doc = ""]
pub mod sar_meas_start1;
#[doc = "Read-write, reset value `0x0204_1000`. Fields: [`R`](sar_touch_ctrl1::R), [`W`](sar_touch_ctrl1::W)."]
pub type SAR_TOUCH_CTRL1 = crate::Reg<sar_touch_ctrl1::SAR_TOUCH_CTRL1_SPEC>;
#[doc = ""]
pub mod sar_touch_ctrl1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_touch_thres::R), [`W`](sar_touch_thres::W)."]
pub type SAR_TOUCH_THRES = crate::Reg<sar_touch_thres::SAR_TOUCH_THRES_SPEC>;
#[doc = ""]
pub mod sar_touch_thres;
#[doc = "Read-only, reset value `0`. Fields: [`R`](sar_touch_out::R)."]
pub type SAR_TOUCH_OUT = crate::Reg<sar_touch_out::SAR_TOUCH_OUT_SPEC>;
#[doc = ""]
pub mod sar_touch_out;
#[doc = "Read-write, reset value `0x0040_0800`. Fields: [`R`](sar_touch_ctrl2::R), [`W`](sar_touch_ctrl2::W)."]
pub type SAR_TOUCH_CTRL2 = crate::Reg<sar_touch_ctrl2::SAR_TOUCH_CTRL2_SPEC>;
#[doc = ""]
pub mod sar_touch_ctrl2;
#[doc = "Read-write, reset value `0x3fff_ffff`. Fields: [`R`](sar_touch_enable::R), [`W`](sar_touch_enable::W)."]
pub type SAR_TOUCH_ENABLE = crate::Reg<sar_touch_enable::SAR_TOUCH_ENABLE_SPEC>;
#[doc = ""]
pub mod sar_touch_enable;
#[doc = "Read-write, reset value `0x0007_0902`. Fields: [`R`](sar_read_ctrl2::R), [`W`](sar_read_ctrl2::W)."]
pub type SAR_READ_CTRL2 = crate::Reg<sar_read_ctrl2::SAR_READ_CTRL2_SPEC>;
#[doc = ""]
pub mod sar_read_ctrl2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_meas_start2::R), [`W`](sar_meas_start2::W)."]
pub type SAR_MEAS_START2 = crate::Reg<sar_meas_start2::SAR_MEAS_START2_SPEC>;
#[doc = ""]
pub mod sar_meas_start2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_dac_ctrl1::R), [`W`](sar_dac_ctrl1::W)."]
pub type SAR_DAC_CTRL1 = crate::Reg<sar_dac_ctrl1::SAR_DAC_CTRL1_SPEC>;
#[doc = ""]
pub mod sar_dac_ctrl1;
#[doc = "Read-write, reset value `0x0300_0000`. Fields: [`R`](sar_dac_ctrl2::R), [`W`](sar_dac_ctrl2::W)."]
pub type SAR_DAC_CTRL2 = crate::Reg<sar_dac_ctrl2::SAR_DAC_CTRL2_SPEC>;
#[doc = ""]
pub mod sar_dac_ctrl2;
#[doc = "Read-write, reset value `0x03`. Fields: [`R`](sar_meas_ctrl2::R), [`W`](sar_meas_ctrl2::W)."]
pub type SAR_MEAS_CTRL2 = crate::Reg<sar_meas_ctrl2::SAR_MEAS_CTRL2_SPEC>;
#[doc = ""]
pub mod sar_meas_ctrl2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](sar_nouse::R), [`W`](sar_nouse::W)."]
pub type SAR_NOUSE = crate::Reg<sar_nouse::SAR_NOUSE_SPEC>;
#[doc = ""]
pub mod sar_nouse;
#[doc = "Read-write, reset value `0x0160_5180`. Fields: [`R`](sardate::R), [`W`](sardate::W)."]
pub type SARDATE = crate::Reg<sardate::SARDATE_SPEC>;
#[doc = ""]
pub mod sardate;
