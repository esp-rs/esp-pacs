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
    #[doc = "0x00 - configure saradc1 reader"]
    #[inline(always)]
    pub const fn sar_reader1_ctrl(self) -> SAR_READER1_CTRL {
        unsafe { <SAR_READER1_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - get saradc1 reader controller status"]
    #[inline(always)]
    pub const fn sar_reader1_status(self) -> SAR_READER1_STATUS {
        unsafe { <SAR_READER1_STATUS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - no public"]
    #[inline(always)]
    pub const fn sar_meas1_ctrl1(self) -> SAR_MEAS1_CTRL1 {
        unsafe { <SAR_MEAS1_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - configure saradc1 controller"]
    #[inline(always)]
    pub const fn sar_meas1_ctrl2(self) -> SAR_MEAS1_CTRL2 {
        unsafe { <SAR_MEAS1_CTRL2>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - configure saradc1 controller"]
    #[inline(always)]
    pub const fn sar_meas1_mux(self) -> SAR_MEAS1_MUX {
        unsafe { <SAR_MEAS1_MUX>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - configure saradc1 controller"]
    #[inline(always)]
    pub const fn sar_atten1(self) -> SAR_ATTEN1 {
        unsafe { <SAR_ATTEN1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - no public"]
    #[inline(always)]
    pub const fn sar_amp_ctrl1(self) -> SAR_AMP_CTRL1 {
        unsafe { <SAR_AMP_CTRL1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - no public"]
    #[inline(always)]
    pub const fn sar_amp_ctrl2(self) -> SAR_AMP_CTRL2 {
        unsafe { <SAR_AMP_CTRL2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - no public"]
    #[inline(always)]
    pub const fn sar_amp_ctrl3(self) -> SAR_AMP_CTRL3 {
        unsafe { <SAR_AMP_CTRL3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - configure saradc2 reader"]
    #[inline(always)]
    pub const fn sar_reader2_ctrl(self) -> SAR_READER2_CTRL {
        unsafe { <SAR_READER2_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - get saradc1 reader controller status"]
    #[inline(always)]
    pub const fn sar_reader2_status(self) -> SAR_READER2_STATUS {
        unsafe { <SAR_READER2_STATUS>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure saradc2 controller"]
    #[inline(always)]
    pub const fn sar_meas2_ctrl1(self) -> SAR_MEAS2_CTRL1 {
        unsafe { <SAR_MEAS2_CTRL1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure saradc2 controller"]
    #[inline(always)]
    pub const fn sar_meas2_ctrl2(self) -> SAR_MEAS2_CTRL2 {
        unsafe { <SAR_MEAS2_CTRL2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - configure saradc2 controller"]
    #[inline(always)]
    pub const fn sar_meas2_mux(self) -> SAR_MEAS2_MUX {
        unsafe { <SAR_MEAS2_MUX>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - configure saradc2 controller"]
    #[inline(always)]
    pub const fn sar_atten2(self) -> SAR_ATTEN2 {
        unsafe { <SAR_ATTEN2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure power of saradc"]
    #[inline(always)]
    pub const fn sar_power_xpd_sar(self) -> SAR_POWER_XPD_SAR {
        unsafe { <SAR_POWER_XPD_SAR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - configure i2c slave address"]
    #[inline(always)]
    pub const fn sar_slave_addr1(self) -> SAR_SLAVE_ADDR1 {
        unsafe { <SAR_SLAVE_ADDR1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - configure i2c slave address"]
    #[inline(always)]
    pub const fn sar_slave_addr2(self) -> SAR_SLAVE_ADDR2 {
        unsafe { <SAR_SLAVE_ADDR2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - configure i2c slave address"]
    #[inline(always)]
    pub const fn sar_slave_addr3(self) -> SAR_SLAVE_ADDR3 {
        unsafe { <SAR_SLAVE_ADDR3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - configure i2c slave address"]
    #[inline(always)]
    pub const fn sar_slave_addr4(self) -> SAR_SLAVE_ADDR4 {
        unsafe { <SAR_SLAVE_ADDR4>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - configure tsens controller"]
    #[inline(always)]
    pub const fn sar_tsens_ctrl(self) -> SAR_TSENS_CTRL {
        unsafe { <SAR_TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - configure tsens controller"]
    #[inline(always)]
    pub const fn sar_tsens_ctrl2(self) -> SAR_TSENS_CTRL2 {
        unsafe { <SAR_TSENS_CTRL2>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - configure rtc i2c controller by sw"]
    #[inline(always)]
    pub const fn sar_i2c_ctrl(self) -> SAR_I2C_CTRL {
        unsafe { <SAR_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - configure touch controller"]
    #[inline(always)]
    pub const fn sar_touch_conf(self) -> SAR_TOUCH_CONF {
        unsafe { <SAR_TOUCH_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - configure touch controller"]
    #[inline(always)]
    pub const fn sar_touch_denoise(self) -> SAR_TOUCH_DENOISE {
        unsafe { <SAR_TOUCH_DENOISE>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64..0x9c - configure touch thres of touch pad"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_THRES1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_thres(self, n: usize) -> SAR_TOUCH_THRES {
        #[allow(clippy::no_effect)]
        [(); 14][n];
        unsafe { <SAR_TOUCH_THRES>::from_ptr(self.ptr.wrapping_add(100 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x64..0x9c - configure touch thres of touch pad"]
    #[inline(always)]
    pub fn sar_touch_thres_iter(self) -> crate::ArrayIter<SAR_TOUCH_THRES> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(100), 4, 14) }
    }
    #[doc = "0x9c - Get touch channel status"]
    #[inline(always)]
    pub const fn sar_touch_chn_st(self) -> SAR_TOUCH_CHN_ST {
        unsafe { <SAR_TOUCH_CHN_ST>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - get touch scan status"]
    #[inline(always)]
    pub const fn sar_touch_scan_status(self) -> SAR_TOUCH_SCAN_STATUS {
        unsafe { <SAR_TOUCH_SCAN_STATUS>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4..0xe0 - Touch channel status"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_STATUS1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_status(self, n: usize) -> SAR_TOUCH_STATUS {
        #[allow(clippy::no_effect)]
        [(); 15][n];
        unsafe { <SAR_TOUCH_STATUS>::from_ptr(self.ptr.wrapping_add(164 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xa4..0xe0 - Touch channel status"]
    #[inline(always)]
    pub fn sar_touch_status_iter(self) -> crate::ArrayIter<SAR_TOUCH_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(164), 4, 15) }
    }
    #[doc = "0xe0 - touch channel status of approach mode"]
    #[inline(always)]
    pub const fn sar_touch_appr_status(self) -> SAR_TOUCH_APPR_STATUS {
        unsafe { <SAR_TOUCH_APPR_STATUS>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - get cocpu status"]
    #[inline(always)]
    pub const fn sar_cocpu_state(self) -> SAR_COCPU_STATE {
        unsafe { <SAR_COCPU_STATE>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - the interrupt raw of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_raw(self) -> SAR_COCPU_INT_RAW {
        unsafe { <SAR_COCPU_INT_RAW>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - the interrupt enable of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_ena(self) -> SAR_COCPU_INT_ENA {
        unsafe { <SAR_COCPU_INT_ENA>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - the interrupt state of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_st(self) -> SAR_COCPU_INT_ST {
        unsafe { <SAR_COCPU_INT_ST>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - the interrupt clear of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_clr(self) -> SAR_COCPU_INT_CLR {
        unsafe { <SAR_COCPU_INT_CLR>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Ulp-riscv debug signal"]
    #[inline(always)]
    pub const fn sar_cocpu_debug(self) -> SAR_COCPU_DEBUG {
        unsafe { <SAR_COCPU_DEBUG>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - no public"]
    #[inline(always)]
    pub const fn sar_hall_ctrl(self) -> SAR_HALL_CTRL {
        unsafe { <SAR_HALL_CTRL>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - no public"]
    #[inline(always)]
    pub const fn sar_nouse(self) -> SAR_NOUSE {
        unsafe { <SAR_NOUSE>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - the peri clock gate of rtc peri"]
    #[inline(always)]
    pub const fn sar_peri_clk_gate_conf(self) -> SAR_PERI_CLK_GATE_CONF {
        unsafe { <SAR_PERI_CLK_GATE_CONF>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - the peri reset of rtc peri"]
    #[inline(always)]
    pub const fn sar_peri_reset_conf(self) -> SAR_PERI_RESET_CONF {
        unsafe { <SAR_PERI_RESET_CONF>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - the interrupt enable of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_ena_w1ts(self) -> SAR_COCPU_INT_ENA_W1TS {
        unsafe { <SAR_COCPU_INT_ENA_W1TS>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - the interrupt enable clear of ulp"]
    #[inline(always)]
    pub const fn sar_cocpu_int_ena_w1tc(self) -> SAR_COCPU_INT_ENA_W1TC {
        unsafe { <SAR_COCPU_INT_ENA_W1TC>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - rtc peri debug configure"]
    #[inline(always)]
    pub const fn sar_debug_conf(self) -> SAR_DEBUG_CONF {
        unsafe { <SAR_DEBUG_CONF>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x1fc - version"]
    #[inline(always)]
    pub const fn sar_sardate(self) -> SAR_SARDATE {
        unsafe { <SAR_SARDATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "configure saradc1 reader\n\nRead-write, reset value `0x2004_0002`. Fields: [`R`](sar_reader1_ctrl::R), [`W`](sar_reader1_ctrl::W)."]
pub type SAR_READER1_CTRL = crate::Reg<sar_reader1_ctrl::SAR_READER1_CTRL_SPEC>;
#[doc = "configure saradc1 reader"]
pub mod sar_reader1_ctrl;
#[doc = "get saradc1 reader controller status\n\nRead-only, reset value `0`. Fields: [`R`](sar_reader1_status::R)."]
pub type SAR_READER1_STATUS = crate::Reg<sar_reader1_status::SAR_READER1_STATUS_SPEC>;
#[doc = "get saradc1 reader controller status"]
pub mod sar_reader1_status;
#[doc = "no public\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_ctrl1::R), [`W`](sar_meas1_ctrl1::W)."]
pub type SAR_MEAS1_CTRL1 = crate::Reg<sar_meas1_ctrl1::SAR_MEAS1_CTRL1_SPEC>;
#[doc = "no public"]
pub mod sar_meas1_ctrl1;
#[doc = "configure saradc1 controller\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_ctrl2::R), [`W`](sar_meas1_ctrl2::W)."]
pub type SAR_MEAS1_CTRL2 = crate::Reg<sar_meas1_ctrl2::SAR_MEAS1_CTRL2_SPEC>;
#[doc = "configure saradc1 controller"]
pub mod sar_meas1_ctrl2;
#[doc = "configure saradc1 controller\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_mux::R), [`W`](sar_meas1_mux::W)."]
pub type SAR_MEAS1_MUX = crate::Reg<sar_meas1_mux::SAR_MEAS1_MUX_SPEC>;
#[doc = "configure saradc1 controller"]
pub mod sar_meas1_mux;
#[doc = "configure saradc1 controller\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten1::R), [`W`](sar_atten1::W)."]
pub type SAR_ATTEN1 = crate::Reg<sar_atten1::SAR_ATTEN1_SPEC>;
#[doc = "configure saradc1 controller"]
pub mod sar_atten1;
#[doc = "no public\n\nRead-write, reset value `0x000a_000a`. Fields: [`R`](sar_amp_ctrl1::R), [`W`](sar_amp_ctrl1::W)."]
pub type SAR_AMP_CTRL1 = crate::Reg<sar_amp_ctrl1::SAR_AMP_CTRL1_SPEC>;
#[doc = "no public"]
pub mod sar_amp_ctrl1;
#[doc = "no public\n\nRead-write, reset value `0x000a_0000`. Fields: [`R`](sar_amp_ctrl2::R), [`W`](sar_amp_ctrl2::W)."]
pub type SAR_AMP_CTRL2 = crate::Reg<sar_amp_ctrl2::SAR_AMP_CTRL2_SPEC>;
#[doc = "no public"]
pub mod sar_amp_ctrl2;
#[doc = "no public\n\nRead-write, reset value `0x0073_38f3`. Fields: [`R`](sar_amp_ctrl3::R), [`W`](sar_amp_ctrl3::W)."]
pub type SAR_AMP_CTRL3 = crate::Reg<sar_amp_ctrl3::SAR_AMP_CTRL3_SPEC>;
#[doc = "no public"]
pub mod sar_amp_ctrl3;
#[doc = "configure saradc2 reader\n\nRead-write, reset value `0x4005_0002`. Fields: [`R`](sar_reader2_ctrl::R), [`W`](sar_reader2_ctrl::W)."]
pub type SAR_READER2_CTRL = crate::Reg<sar_reader2_ctrl::SAR_READER2_CTRL_SPEC>;
#[doc = "configure saradc2 reader"]
pub mod sar_reader2_ctrl;
#[doc = "get saradc1 reader controller status\n\nRead-only, reset value `0`. Fields: [`R`](sar_reader2_status::R)."]
pub type SAR_READER2_STATUS = crate::Reg<sar_reader2_status::SAR_READER2_STATUS_SPEC>;
#[doc = "get saradc1 reader controller status"]
pub mod sar_reader2_status;
#[doc = "configure saradc2 controller\n\nRead-write, reset value `0x0702_0200`. Fields: [`R`](sar_meas2_ctrl1::R), [`W`](sar_meas2_ctrl1::W)."]
pub type SAR_MEAS2_CTRL1 = crate::Reg<sar_meas2_ctrl1::SAR_MEAS2_CTRL1_SPEC>;
#[doc = "configure saradc2 controller"]
pub mod sar_meas2_ctrl1;
#[doc = "configure saradc2 controller\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas2_ctrl2::R), [`W`](sar_meas2_ctrl2::W)."]
pub type SAR_MEAS2_CTRL2 = crate::Reg<sar_meas2_ctrl2::SAR_MEAS2_CTRL2_SPEC>;
#[doc = "configure saradc2 controller"]
pub mod sar_meas2_ctrl2;
#[doc = "configure saradc2 controller\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas2_mux::R), [`W`](sar_meas2_mux::W)."]
pub type SAR_MEAS2_MUX = crate::Reg<sar_meas2_mux::SAR_MEAS2_MUX_SPEC>;
#[doc = "configure saradc2 controller"]
pub mod sar_meas2_mux;
#[doc = "configure saradc2 controller\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten2::R), [`W`](sar_atten2::W)."]
pub type SAR_ATTEN2 = crate::Reg<sar_atten2::SAR_ATTEN2_SPEC>;
#[doc = "configure saradc2 controller"]
pub mod sar_atten2;
#[doc = "configure power of saradc\n\nRead-write, reset value `0`. Fields: [`R`](sar_power_xpd_sar::R), [`W`](sar_power_xpd_sar::W)."]
pub type SAR_POWER_XPD_SAR = crate::Reg<sar_power_xpd_sar::SAR_POWER_XPD_SAR_SPEC>;
#[doc = "configure power of saradc"]
pub mod sar_power_xpd_sar;
#[doc = "configure i2c slave address\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr1::R), [`W`](sar_slave_addr1::W)."]
pub type SAR_SLAVE_ADDR1 = crate::Reg<sar_slave_addr1::SAR_SLAVE_ADDR1_SPEC>;
#[doc = "configure i2c slave address"]
pub mod sar_slave_addr1;
#[doc = "configure i2c slave address\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr2::R), [`W`](sar_slave_addr2::W)."]
pub type SAR_SLAVE_ADDR2 = crate::Reg<sar_slave_addr2::SAR_SLAVE_ADDR2_SPEC>;
#[doc = "configure i2c slave address"]
pub mod sar_slave_addr2;
#[doc = "configure i2c slave address\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr3::R), [`W`](sar_slave_addr3::W)."]
pub type SAR_SLAVE_ADDR3 = crate::Reg<sar_slave_addr3::SAR_SLAVE_ADDR3_SPEC>;
#[doc = "configure i2c slave address"]
pub mod sar_slave_addr3;
#[doc = "configure i2c slave address\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr4::R), [`W`](sar_slave_addr4::W)."]
pub type SAR_SLAVE_ADDR4 = crate::Reg<sar_slave_addr4::SAR_SLAVE_ADDR4_SPEC>;
#[doc = "configure i2c slave address"]
pub mod sar_slave_addr4;
#[doc = "configure tsens controller\n\nRead-write, reset value `0x0001_9000`. Fields: [`R`](sar_tsens_ctrl::R), [`W`](sar_tsens_ctrl::W)."]
pub type SAR_TSENS_CTRL = crate::Reg<sar_tsens_ctrl::SAR_TSENS_CTRL_SPEC>;
#[doc = "configure tsens controller"]
pub mod sar_tsens_ctrl;
#[doc = "configure tsens controller\n\nRead-write, reset value `0x4002`. Fields: [`R`](sar_tsens_ctrl2::R), [`W`](sar_tsens_ctrl2::W)."]
pub type SAR_TSENS_CTRL2 = crate::Reg<sar_tsens_ctrl2::SAR_TSENS_CTRL2_SPEC>;
#[doc = "configure tsens controller"]
pub mod sar_tsens_ctrl2;
#[doc = "configure rtc i2c controller by sw\n\nRead-write, reset value `0`. Fields: [`R`](sar_i2c_ctrl::R), [`W`](sar_i2c_ctrl::W)."]
pub type SAR_I2C_CTRL = crate::Reg<sar_i2c_ctrl::SAR_I2C_CTRL_SPEC>;
#[doc = "configure rtc i2c controller by sw"]
pub mod sar_i2c_ctrl;
#[doc = "configure touch controller\n\nRead-write, reset value `0xfff0_7fff`. Fields: [`R`](sar_touch_conf::R), [`W`](sar_touch_conf::W)."]
pub type SAR_TOUCH_CONF = crate::Reg<sar_touch_conf::SAR_TOUCH_CONF_SPEC>;
#[doc = "configure touch controller"]
pub mod sar_touch_conf;
#[doc = "configure touch controller\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_denoise::R)."]
pub type SAR_TOUCH_DENOISE = crate::Reg<sar_touch_denoise::SAR_TOUCH_DENOISE_SPEC>;
#[doc = "configure touch controller"]
pub mod sar_touch_denoise;
#[doc = "configure touch thres of touch pad\n\nRead-write, reset value `0`. Fields: [`R`](sar_touch_thres::R), [`W`](sar_touch_thres::W)."]
pub type SAR_TOUCH_THRES = crate::Reg<sar_touch_thres::SAR_TOUCH_THRES_SPEC>;
#[doc = "configure touch thres of touch pad"]
pub mod sar_touch_thres;
#[doc = "Get touch channel status\n\nRead-write, reset value `0`. Fields: [`R`](sar_touch_chn_st::R), [`W`](sar_touch_chn_st::W)."]
pub type SAR_TOUCH_CHN_ST = crate::Reg<sar_touch_chn_st::SAR_TOUCH_CHN_ST_SPEC>;
#[doc = "Get touch channel status"]
pub mod sar_touch_chn_st;
#[doc = "get touch scan status\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_scan_status::R)."]
pub type SAR_TOUCH_SCAN_STATUS = crate::Reg<sar_touch_scan_status::SAR_TOUCH_SCAN_STATUS_SPEC>;
#[doc = "get touch scan status"]
pub mod sar_touch_scan_status;
#[doc = "Touch channel status\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_status::R)."]
pub type SAR_TOUCH_STATUS = crate::Reg<sar_touch_status::SAR_TOUCH_STATUS_SPEC>;
#[doc = "Touch channel status"]
pub mod sar_touch_status;
#[doc = "touch channel status of approach mode\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_appr_status::R)."]
pub type SAR_TOUCH_APPR_STATUS = crate::Reg<sar_touch_appr_status::SAR_TOUCH_APPR_STATUS_SPEC>;
#[doc = "touch channel status of approach mode"]
pub mod sar_touch_appr_status;
#[doc = "get cocpu status\n\nRead-write, reset value `0`. Fields: [`R`](sar_cocpu_state::R), [`W`](sar_cocpu_state::W)."]
pub type SAR_COCPU_STATE = crate::Reg<sar_cocpu_state::SAR_COCPU_STATE_SPEC>;
#[doc = "get cocpu status"]
pub mod sar_cocpu_state;
#[doc = "the interrupt raw of ulp\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_raw::R)."]
pub type SAR_COCPU_INT_RAW = crate::Reg<sar_cocpu_int_raw::SAR_COCPU_INT_RAW_SPEC>;
#[doc = "the interrupt raw of ulp"]
pub mod sar_cocpu_int_raw;
#[doc = "the interrupt enable of ulp\n\nRead-write, reset value `0`. Fields: [`R`](sar_cocpu_int_ena::R), [`W`](sar_cocpu_int_ena::W)."]
pub type SAR_COCPU_INT_ENA = crate::Reg<sar_cocpu_int_ena::SAR_COCPU_INT_ENA_SPEC>;
#[doc = "the interrupt enable of ulp"]
pub mod sar_cocpu_int_ena;
#[doc = "the interrupt state of ulp\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_st::R)."]
pub type SAR_COCPU_INT_ST = crate::Reg<sar_cocpu_int_st::SAR_COCPU_INT_ST_SPEC>;
#[doc = "the interrupt state of ulp"]
pub mod sar_cocpu_int_st;
#[doc = "the interrupt clear of ulp\n\nWrite-only, reset value `0`. Fields: [`W`](sar_cocpu_int_clr::W)."]
pub type SAR_COCPU_INT_CLR = crate::Reg<sar_cocpu_int_clr::SAR_COCPU_INT_CLR_SPEC>;
#[doc = "the interrupt clear of ulp"]
pub mod sar_cocpu_int_clr;
#[doc = "Ulp-riscv debug signal\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_debug::R)."]
pub type SAR_COCPU_DEBUG = crate::Reg<sar_cocpu_debug::SAR_COCPU_DEBUG_SPEC>;
#[doc = "Ulp-riscv debug signal"]
pub mod sar_cocpu_debug;
#[doc = "no public\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](sar_hall_ctrl::R), [`W`](sar_hall_ctrl::W)."]
pub type SAR_HALL_CTRL = crate::Reg<sar_hall_ctrl::SAR_HALL_CTRL_SPEC>;
#[doc = "no public"]
pub mod sar_hall_ctrl;
#[doc = "no public\n\nRead-write, reset value `0`. Fields: [`R`](sar_nouse::R), [`W`](sar_nouse::W)."]
pub type SAR_NOUSE = crate::Reg<sar_nouse::SAR_NOUSE_SPEC>;
#[doc = "no public"]
pub mod sar_nouse;
#[doc = "the peri clock gate of rtc peri\n\nRead-write, reset value `0`. Fields: [`R`](sar_peri_clk_gate_conf::R), [`W`](sar_peri_clk_gate_conf::W)."]
pub type SAR_PERI_CLK_GATE_CONF = crate::Reg<sar_peri_clk_gate_conf::SAR_PERI_CLK_GATE_CONF_SPEC>;
#[doc = "the peri clock gate of rtc peri"]
pub mod sar_peri_clk_gate_conf;
#[doc = "the peri reset of rtc peri\n\nRead-write, reset value `0`. Fields: [`R`](sar_peri_reset_conf::R), [`W`](sar_peri_reset_conf::W)."]
pub type SAR_PERI_RESET_CONF = crate::Reg<sar_peri_reset_conf::SAR_PERI_RESET_CONF_SPEC>;
#[doc = "the peri reset of rtc peri"]
pub mod sar_peri_reset_conf;
#[doc = "the interrupt enable of ulp\n\nWrite-only, reset value `0`. Fields: [`W`](sar_cocpu_int_ena_w1ts::W)."]
pub type SAR_COCPU_INT_ENA_W1TS = crate::Reg<sar_cocpu_int_ena_w1ts::SAR_COCPU_INT_ENA_W1TS_SPEC>;
#[doc = "the interrupt enable of ulp"]
pub mod sar_cocpu_int_ena_w1ts;
#[doc = "the interrupt enable clear of ulp\n\nWrite-only, reset value `0`. Fields: [`W`](sar_cocpu_int_ena_w1tc::W)."]
pub type SAR_COCPU_INT_ENA_W1TC = crate::Reg<sar_cocpu_int_ena_w1tc::SAR_COCPU_INT_ENA_W1TC_SPEC>;
#[doc = "the interrupt enable clear of ulp"]
pub mod sar_cocpu_int_ena_w1tc;
#[doc = "rtc peri debug configure\n\nRead-write, reset value `0`. Fields: [`R`](sar_debug_conf::R), [`W`](sar_debug_conf::W)."]
pub type SAR_DEBUG_CONF = crate::Reg<sar_debug_conf::SAR_DEBUG_CONF_SPEC>;
#[doc = "rtc peri debug configure"]
pub mod sar_debug_conf;
#[doc = "version\n\nRead-write, reset value `0x0210_1180`. Fields: [`R`](sar_sardate::R), [`W`](sar_sardate::W)."]
pub type SAR_SARDATE = crate::Reg<sar_sardate::SAR_SARDATE_SPEC>;
#[doc = "version"]
pub mod sar_sardate;
