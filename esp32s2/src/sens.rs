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
    #[doc = "0x00 - RTC ADC1 data and sampling control"]
    #[inline(always)]
    pub const fn sar_reader1_ctrl(self) -> SAR_READER1_CTRL {
        unsafe { <SAR_READER1_CTRL>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - saradc1 status for debug"]
    #[inline(always)]
    pub const fn sar_reader1_status(self) -> SAR_READER1_STATUS {
        unsafe { <SAR_READER1_STATUS>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Configure RTC ADC1 controller"]
    #[inline(always)]
    pub const fn sar_meas1_ctrl1(self) -> SAR_MEAS1_CTRL1 {
        unsafe { <SAR_MEAS1_CTRL1>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Control RTC ADC1 conversion and status"]
    #[inline(always)]
    pub const fn sar_meas1_ctrl2(self) -> SAR_MEAS1_CTRL2 {
        unsafe { <SAR_MEAS1_CTRL2>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Select the controller for SAR ADC1"]
    #[inline(always)]
    pub const fn sar_meas1_mux(self) -> SAR_MEAS1_MUX {
        unsafe { <SAR_MEAS1_MUX>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Configure SAR ADC1 attenuation"]
    #[inline(always)]
    pub const fn sar_atten1(self) -> SAR_ATTEN1 {
        unsafe { <SAR_ATTEN1>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - AMP control"]
    #[inline(always)]
    pub const fn sar_amp_ctrl1(self) -> SAR_AMP_CTRL1 {
        unsafe { <SAR_AMP_CTRL1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - AMP control"]
    #[inline(always)]
    pub const fn sar_amp_ctrl2(self) -> SAR_AMP_CTRL2 {
        unsafe { <SAR_AMP_CTRL2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - AMP control register"]
    #[inline(always)]
    pub const fn sar_amp_ctrl3(self) -> SAR_AMP_CTRL3 {
        unsafe { <SAR_AMP_CTRL3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - RTC ADC2 data and sampling control"]
    #[inline(always)]
    pub const fn sar_reader2_ctrl(self) -> SAR_READER2_CTRL {
        unsafe { <SAR_READER2_CTRL>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - saradc2 status for debug"]
    #[inline(always)]
    pub const fn sar_reader2_status(self) -> SAR_READER2_STATUS {
        unsafe { <SAR_READER2_STATUS>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure rtc saradc2"]
    #[inline(always)]
    pub const fn sar_meas2_ctrl1(self) -> SAR_MEAS2_CTRL1 {
        unsafe { <SAR_MEAS2_CTRL1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Control RTC ADC2 conversion and status"]
    #[inline(always)]
    pub const fn sar_meas2_ctrl2(self) -> SAR_MEAS2_CTRL2 {
        unsafe { <SAR_MEAS2_CTRL2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Select the controller for SAR ADC2"]
    #[inline(always)]
    pub const fn sar_meas2_mux(self) -> SAR_MEAS2_MUX {
        unsafe { <SAR_MEAS2_MUX>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Configure SAR ADC2 attenuation"]
    #[inline(always)]
    pub const fn sar_atten2(self) -> SAR_ATTEN2 {
        unsafe { <SAR_ATTEN2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - configure saradc’s power by sw"]
    #[inline(always)]
    pub const fn sar_power_xpd_sar(self) -> SAR_POWER_XPD_SAR {
        unsafe { <SAR_POWER_XPD_SAR>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Configure slave addresses 0-1 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr1(self) -> SAR_SLAVE_ADDR1 {
        unsafe { <SAR_SLAVE_ADDR1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Configure slave addresses 2-3 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr2(self) -> SAR_SLAVE_ADDR2 {
        unsafe { <SAR_SLAVE_ADDR2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Configure slave addresses 4-5 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr3(self) -> SAR_SLAVE_ADDR3 {
        unsafe { <SAR_SLAVE_ADDR3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Configure slave addresses 6-7 of RTC I2C"]
    #[inline(always)]
    pub const fn sar_slave_addr4(self) -> SAR_SLAVE_ADDR4 {
        unsafe { <SAR_SLAVE_ADDR4>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Temperature sensor data control"]
    #[inline(always)]
    pub const fn sar_tsens_ctrl(self) -> SAR_TSENS_CTRL {
        unsafe { <SAR_TSENS_CTRL>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Temperature sensor control"]
    #[inline(always)]
    pub const fn sar_tsens_ctrl2(self) -> SAR_TSENS_CTRL2 {
        unsafe { <SAR_TSENS_CTRL2>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Configure RTC I2C transmission"]
    #[inline(always)]
    pub const fn sar_i2c_ctrl(self) -> SAR_I2C_CTRL {
        unsafe { <SAR_I2C_CTRL>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Touch sensor configuration register"]
    #[inline(always)]
    pub const fn sar_touch_conf(self) -> SAR_TOUCH_CONF {
        unsafe { <SAR_TOUCH_CONF>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60..0x98 - Finger threshold for touch pad %s"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_THRES1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_thres(self, n: usize) -> SAR_TOUCH_THRES {
        #[allow(clippy::no_effect)]
        [(); 14][n];
        unsafe { <SAR_TOUCH_THRES>::from_ptr(self.ptr.wrapping_add(96 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x60..0x98 - Finger threshold for touch pad %s"]
    #[inline(always)]
    pub fn sar_touch_thres_iter(self) -> crate::ArrayIter<SAR_TOUCH_THRES> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(96), 4, 14) }
    }
    #[doc = "0xd4 - Touch channel status register"]
    #[inline(always)]
    pub const fn sar_touch_chn_st(self) -> SAR_TOUCH_CHN_ST {
        unsafe { <SAR_TOUCH_CHN_ST>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Status of touch controller"]
    #[inline(always)]
    pub const fn sar_touch_scan_status(self) -> SAR_TOUCH_SCAN_STATUS {
        unsafe { <SAR_TOUCH_SCAN_STATUS>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc..0x118 - Touch channel status"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of register in the array. `n == 0` corresponds to `SAR_TOUCH_STATUS1` register.</div>"]
    #[inline(always)]
    pub const fn sar_touch_status(self, n: usize) -> SAR_TOUCH_STATUS {
        #[allow(clippy::no_effect)]
        [(); 15][n];
        unsafe { <SAR_TOUCH_STATUS>::from_ptr(self.ptr.wrapping_add(220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xdc..0x118 - Touch channel status"]
    #[inline(always)]
    pub fn sar_touch_status_iter(self) -> crate::ArrayIter<SAR_TOUCH_STATUS> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(220), 4, 15) }
    }
    #[doc = "0x118 - Touch approach count status"]
    #[inline(always)]
    pub const fn sar_touch_appr_status(self) -> SAR_TOUCH_APPR_STATUS {
        unsafe { <SAR_TOUCH_APPR_STATUS>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - DAC control"]
    #[inline(always)]
    pub const fn sar_dac_ctrl1(self) -> SAR_DAC_CTRL1 {
        unsafe { <SAR_DAC_CTRL1>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - DAC output control"]
    #[inline(always)]
    pub const fn sar_dac_ctrl2(self) -> SAR_DAC_CTRL2 {
        unsafe { <SAR_DAC_CTRL2>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - ULP-RISCV status"]
    #[inline(always)]
    pub const fn sar_cocpu_state(self) -> SAR_COCPU_STATE {
        unsafe { <SAR_COCPU_STATE>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Interrupt raw bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_raw(self) -> SAR_COCPU_INT_RAW {
        unsafe { <SAR_COCPU_INT_RAW>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Interrupt enable bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_ena(self) -> SAR_COCPU_INT_ENA {
        unsafe { <SAR_COCPU_INT_ENA>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Interrupt status bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_st(self) -> SAR_COCPU_INT_ST {
        unsafe { <SAR_COCPU_INT_ST>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Interrupt clear bit of ULP-RISCV"]
    #[inline(always)]
    pub const fn sar_cocpu_int_clr(self) -> SAR_COCPU_INT_CLR {
        unsafe { <SAR_COCPU_INT_CLR>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - ULP-RISCV debug register"]
    #[inline(always)]
    pub const fn sar_cocpu_debug(self) -> SAR_COCPU_DEBUG {
        unsafe { <SAR_COCPU_DEBUG>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - hall control"]
    #[inline(always)]
    pub const fn sar_hall_ctrl(self) -> SAR_HALL_CTRL {
        unsafe { <SAR_HALL_CTRL>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - sar nouse"]
    #[inline(always)]
    pub const fn sar_nouse(self) -> SAR_NOUSE {
        unsafe { <SAR_NOUSE>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Configure and reset IO MUX"]
    #[inline(always)]
    pub const fn sar_io_mux_conf(self) -> SAR_IO_MUX_CONF {
        unsafe { <SAR_IO_MUX_CONF>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Version Control Register"]
    #[inline(always)]
    pub const fn sardate(self) -> SARDATE {
        unsafe { <SARDATE>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
}
#[doc = "RTC ADC1 data and sampling control\n\nRead-write, reset value `0x2004_0002`. Fields: [`R`](sar_reader1_ctrl::R), [`W`](sar_reader1_ctrl::W)."]
pub type SAR_READER1_CTRL = crate::Reg<sar_reader1_ctrl::SAR_READER1_CTRL_SPEC>;
#[doc = "RTC ADC1 data and sampling control"]
pub mod sar_reader1_ctrl;
#[doc = "saradc1 status for debug\n\nRead-only, reset value `0`. Fields: [`R`](sar_reader1_status::R)."]
pub type SAR_READER1_STATUS = crate::Reg<sar_reader1_status::SAR_READER1_STATUS_SPEC>;
#[doc = "saradc1 status for debug"]
pub mod sar_reader1_status;
#[doc = "Configure RTC ADC1 controller\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_ctrl1::R), [`W`](sar_meas1_ctrl1::W)."]
pub type SAR_MEAS1_CTRL1 = crate::Reg<sar_meas1_ctrl1::SAR_MEAS1_CTRL1_SPEC>;
#[doc = "Configure RTC ADC1 controller"]
pub mod sar_meas1_ctrl1;
#[doc = "Control RTC ADC1 conversion and status\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_ctrl2::R), [`W`](sar_meas1_ctrl2::W)."]
pub type SAR_MEAS1_CTRL2 = crate::Reg<sar_meas1_ctrl2::SAR_MEAS1_CTRL2_SPEC>;
#[doc = "Control RTC ADC1 conversion and status"]
pub mod sar_meas1_ctrl2;
#[doc = "Select the controller for SAR ADC1\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas1_mux::R), [`W`](sar_meas1_mux::W)."]
pub type SAR_MEAS1_MUX = crate::Reg<sar_meas1_mux::SAR_MEAS1_MUX_SPEC>;
#[doc = "Select the controller for SAR ADC1"]
pub mod sar_meas1_mux;
#[doc = "Configure SAR ADC1 attenuation\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten1::R), [`W`](sar_atten1::W)."]
pub type SAR_ATTEN1 = crate::Reg<sar_atten1::SAR_ATTEN1_SPEC>;
#[doc = "Configure SAR ADC1 attenuation"]
pub mod sar_atten1;
#[doc = "AMP control\n\nRead-write, reset value `0x000a_000a`. Fields: [`R`](sar_amp_ctrl1::R), [`W`](sar_amp_ctrl1::W)."]
pub type SAR_AMP_CTRL1 = crate::Reg<sar_amp_ctrl1::SAR_AMP_CTRL1_SPEC>;
#[doc = "AMP control"]
pub mod sar_amp_ctrl1;
#[doc = "AMP control\n\nRead-write, reset value `0x000a_0000`. Fields: [`R`](sar_amp_ctrl2::R), [`W`](sar_amp_ctrl2::W)."]
pub type SAR_AMP_CTRL2 = crate::Reg<sar_amp_ctrl2::SAR_AMP_CTRL2_SPEC>;
#[doc = "AMP control"]
pub mod sar_amp_ctrl2;
#[doc = "AMP control register\n\nRead-write, reset value `0x0073_38f3`. Fields: [`R`](sar_amp_ctrl3::R), [`W`](sar_amp_ctrl3::W)."]
pub type SAR_AMP_CTRL3 = crate::Reg<sar_amp_ctrl3::SAR_AMP_CTRL3_SPEC>;
#[doc = "AMP control register"]
pub mod sar_amp_ctrl3;
#[doc = "RTC ADC2 data and sampling control\n\nRead-write, reset value `0x4005_0002`. Fields: [`R`](sar_reader2_ctrl::R), [`W`](sar_reader2_ctrl::W)."]
pub type SAR_READER2_CTRL = crate::Reg<sar_reader2_ctrl::SAR_READER2_CTRL_SPEC>;
#[doc = "RTC ADC2 data and sampling control"]
pub mod sar_reader2_ctrl;
#[doc = "saradc2 status for debug\n\nRead-only, reset value `0`. Fields: [`R`](sar_reader2_status::R)."]
pub type SAR_READER2_STATUS = crate::Reg<sar_reader2_status::SAR_READER2_STATUS_SPEC>;
#[doc = "saradc2 status for debug"]
pub mod sar_reader2_status;
#[doc = "configure rtc saradc2\n\nRead-write, reset value `0x0702_0200`. Fields: [`R`](sar_meas2_ctrl1::R), [`W`](sar_meas2_ctrl1::W)."]
pub type SAR_MEAS2_CTRL1 = crate::Reg<sar_meas2_ctrl1::SAR_MEAS2_CTRL1_SPEC>;
#[doc = "configure rtc saradc2"]
pub mod sar_meas2_ctrl1;
#[doc = "Control RTC ADC2 conversion and status\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas2_ctrl2::R), [`W`](sar_meas2_ctrl2::W)."]
pub type SAR_MEAS2_CTRL2 = crate::Reg<sar_meas2_ctrl2::SAR_MEAS2_CTRL2_SPEC>;
#[doc = "Control RTC ADC2 conversion and status"]
pub mod sar_meas2_ctrl2;
#[doc = "Select the controller for SAR ADC2\n\nRead-write, reset value `0`. Fields: [`R`](sar_meas2_mux::R), [`W`](sar_meas2_mux::W)."]
pub type SAR_MEAS2_MUX = crate::Reg<sar_meas2_mux::SAR_MEAS2_MUX_SPEC>;
#[doc = "Select the controller for SAR ADC2"]
pub mod sar_meas2_mux;
#[doc = "Configure SAR ADC2 attenuation\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](sar_atten2::R), [`W`](sar_atten2::W)."]
pub type SAR_ATTEN2 = crate::Reg<sar_atten2::SAR_ATTEN2_SPEC>;
#[doc = "Configure SAR ADC2 attenuation"]
pub mod sar_atten2;
#[doc = "configure saradc’s power by sw\n\nRead-write, reset value `0`. Fields: [`R`](sar_power_xpd_sar::R), [`W`](sar_power_xpd_sar::W)."]
pub type SAR_POWER_XPD_SAR = crate::Reg<sar_power_xpd_sar::SAR_POWER_XPD_SAR_SPEC>;
#[doc = "configure saradc’s power by sw"]
pub mod sar_power_xpd_sar;
#[doc = "Configure slave addresses 0-1 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr1::R), [`W`](sar_slave_addr1::W)."]
pub type SAR_SLAVE_ADDR1 = crate::Reg<sar_slave_addr1::SAR_SLAVE_ADDR1_SPEC>;
#[doc = "Configure slave addresses 0-1 of RTC I2C"]
pub mod sar_slave_addr1;
#[doc = "Configure slave addresses 2-3 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr2::R), [`W`](sar_slave_addr2::W)."]
pub type SAR_SLAVE_ADDR2 = crate::Reg<sar_slave_addr2::SAR_SLAVE_ADDR2_SPEC>;
#[doc = "Configure slave addresses 2-3 of RTC I2C"]
pub mod sar_slave_addr2;
#[doc = "Configure slave addresses 4-5 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr3::R), [`W`](sar_slave_addr3::W)."]
pub type SAR_SLAVE_ADDR3 = crate::Reg<sar_slave_addr3::SAR_SLAVE_ADDR3_SPEC>;
#[doc = "Configure slave addresses 4-5 of RTC I2C"]
pub mod sar_slave_addr3;
#[doc = "Configure slave addresses 6-7 of RTC I2C\n\nRead-write, reset value `0`. Fields: [`R`](sar_slave_addr4::R), [`W`](sar_slave_addr4::W)."]
pub type SAR_SLAVE_ADDR4 = crate::Reg<sar_slave_addr4::SAR_SLAVE_ADDR4_SPEC>;
#[doc = "Configure slave addresses 6-7 of RTC I2C"]
pub mod sar_slave_addr4;
#[doc = "Temperature sensor data control\n\nRead-write, reset value `0x0001_9000`. Fields: [`R`](sar_tsens_ctrl::R), [`W`](sar_tsens_ctrl::W)."]
pub type SAR_TSENS_CTRL = crate::Reg<sar_tsens_ctrl::SAR_TSENS_CTRL_SPEC>;
#[doc = "Temperature sensor data control"]
pub mod sar_tsens_ctrl;
#[doc = "Temperature sensor control\n\nRead-write, reset value `0x4002`. Fields: [`R`](sar_tsens_ctrl2::R), [`W`](sar_tsens_ctrl2::W)."]
pub type SAR_TSENS_CTRL2 = crate::Reg<sar_tsens_ctrl2::SAR_TSENS_CTRL2_SPEC>;
#[doc = "Temperature sensor control"]
pub mod sar_tsens_ctrl2;
#[doc = "Configure RTC I2C transmission\n\nRead-write, reset value `0`. Fields: [`R`](sar_i2c_ctrl::R), [`W`](sar_i2c_ctrl::W)."]
pub type SAR_I2C_CTRL = crate::Reg<sar_i2c_ctrl::SAR_I2C_CTRL_SPEC>;
#[doc = "Configure RTC I2C transmission"]
pub mod sar_i2c_ctrl;
#[doc = "Touch sensor configuration register\n\nRead-write, reset value `0xfff0_7fff`. Fields: [`R`](sar_touch_conf::R), [`W`](sar_touch_conf::W)."]
pub type SAR_TOUCH_CONF = crate::Reg<sar_touch_conf::SAR_TOUCH_CONF_SPEC>;
#[doc = "Touch sensor configuration register"]
pub mod sar_touch_conf;
#[doc = "Finger threshold for touch pad %s\n\nRead-write, reset value `0`. Fields: [`R`](sar_touch_thres::R), [`W`](sar_touch_thres::W)."]
pub type SAR_TOUCH_THRES = crate::Reg<sar_touch_thres::SAR_TOUCH_THRES_SPEC>;
#[doc = "Finger threshold for touch pad %s"]
pub mod sar_touch_thres;
#[doc = "Touch channel status register\n\nRead-write, reset value `0`. Fields: [`R`](sar_touch_chn_st::R), [`W`](sar_touch_chn_st::W)."]
pub type SAR_TOUCH_CHN_ST = crate::Reg<sar_touch_chn_st::SAR_TOUCH_CHN_ST_SPEC>;
#[doc = "Touch channel status register"]
pub mod sar_touch_chn_st;
#[doc = "Status of touch controller\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_scan_status::R)."]
pub type SAR_TOUCH_SCAN_STATUS = crate::Reg<sar_touch_scan_status::SAR_TOUCH_SCAN_STATUS_SPEC>;
#[doc = "Status of touch controller"]
pub mod sar_touch_scan_status;
#[doc = "Touch channel status\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_status::R)."]
pub type SAR_TOUCH_STATUS = crate::Reg<sar_touch_status::SAR_TOUCH_STATUS_SPEC>;
#[doc = "Touch channel status"]
pub mod sar_touch_status;
#[doc = "Touch approach count status\n\nRead-only, reset value `0`. Fields: [`R`](sar_touch_appr_status::R)."]
pub type SAR_TOUCH_APPR_STATUS = crate::Reg<sar_touch_appr_status::SAR_TOUCH_APPR_STATUS_SPEC>;
#[doc = "Touch approach count status"]
pub mod sar_touch_appr_status;
#[doc = "DAC control\n\nRead-write, reset value `0`. Fields: [`R`](sar_dac_ctrl1::R), [`W`](sar_dac_ctrl1::W)."]
pub type SAR_DAC_CTRL1 = crate::Reg<sar_dac_ctrl1::SAR_DAC_CTRL1_SPEC>;
#[doc = "DAC control"]
pub mod sar_dac_ctrl1;
#[doc = "DAC output control\n\nRead-write, reset value `0x0300_0000`. Fields: [`R`](sar_dac_ctrl2::R), [`W`](sar_dac_ctrl2::W)."]
pub type SAR_DAC_CTRL2 = crate::Reg<sar_dac_ctrl2::SAR_DAC_CTRL2_SPEC>;
#[doc = "DAC output control"]
pub mod sar_dac_ctrl2;
#[doc = "ULP-RISCV status\n\nRead-write, reset value `0`. Fields: [`R`](sar_cocpu_state::R), [`W`](sar_cocpu_state::W)."]
pub type SAR_COCPU_STATE = crate::Reg<sar_cocpu_state::SAR_COCPU_STATE_SPEC>;
#[doc = "ULP-RISCV status"]
pub mod sar_cocpu_state;
#[doc = "Interrupt raw bit of ULP-RISCV\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_raw::R)."]
pub type SAR_COCPU_INT_RAW = crate::Reg<sar_cocpu_int_raw::SAR_COCPU_INT_RAW_SPEC>;
#[doc = "Interrupt raw bit of ULP-RISCV"]
pub mod sar_cocpu_int_raw;
#[doc = "Interrupt enable bit of ULP-RISCV\n\nRead-write, reset value `0`. Fields: [`R`](sar_cocpu_int_ena::R), [`W`](sar_cocpu_int_ena::W)."]
pub type SAR_COCPU_INT_ENA = crate::Reg<sar_cocpu_int_ena::SAR_COCPU_INT_ENA_SPEC>;
#[doc = "Interrupt enable bit of ULP-RISCV"]
pub mod sar_cocpu_int_ena;
#[doc = "Interrupt status bit of ULP-RISCV\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_int_st::R)."]
pub type SAR_COCPU_INT_ST = crate::Reg<sar_cocpu_int_st::SAR_COCPU_INT_ST_SPEC>;
#[doc = "Interrupt status bit of ULP-RISCV"]
pub mod sar_cocpu_int_st;
#[doc = "Interrupt clear bit of ULP-RISCV\n\nWrite-only, reset value `0`. Fields: [`W`](sar_cocpu_int_clr::W)."]
pub type SAR_COCPU_INT_CLR = crate::Reg<sar_cocpu_int_clr::SAR_COCPU_INT_CLR_SPEC>;
#[doc = "Interrupt clear bit of ULP-RISCV"]
pub mod sar_cocpu_int_clr;
#[doc = "ULP-RISCV debug register\n\nRead-only, reset value `0`. Fields: [`R`](sar_cocpu_debug::R)."]
pub type SAR_COCPU_DEBUG = crate::Reg<sar_cocpu_debug::SAR_COCPU_DEBUG_SPEC>;
#[doc = "ULP-RISCV debug register"]
pub mod sar_cocpu_debug;
#[doc = "hall control\n\nRead-write, reset value `0xa000_0000`. Fields: [`R`](sar_hall_ctrl::R), [`W`](sar_hall_ctrl::W)."]
pub type SAR_HALL_CTRL = crate::Reg<sar_hall_ctrl::SAR_HALL_CTRL_SPEC>;
#[doc = "hall control"]
pub mod sar_hall_ctrl;
#[doc = "sar nouse\n\nRead-write, reset value `0`. Fields: [`R`](sar_nouse::R), [`W`](sar_nouse::W)."]
pub type SAR_NOUSE = crate::Reg<sar_nouse::SAR_NOUSE_SPEC>;
#[doc = "sar nouse"]
pub mod sar_nouse;
#[doc = "Configure and reset IO MUX\n\nRead-write, reset value `0`. Fields: [`R`](sar_io_mux_conf::R), [`W`](sar_io_mux_conf::W)."]
pub type SAR_IO_MUX_CONF = crate::Reg<sar_io_mux_conf::SAR_IO_MUX_CONF_SPEC>;
#[doc = "Configure and reset IO MUX"]
pub mod sar_io_mux_conf;
#[doc = "Version Control Register\n\nRead-write, reset value `0x0190_6140`. Fields: [`R`](sardate::R), [`W`](sardate::W)."]
pub type SARDATE = crate::Reg<sardate::SARDATE_SPEC>;
#[doc = "Version Control Register"]
pub mod sardate;
