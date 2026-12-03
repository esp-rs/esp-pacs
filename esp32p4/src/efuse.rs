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
    #[doc = "0x00..0x20 - Represents pgm_data%s"]
    #[inline(always)]
    pub const fn pgm_data(self, n: usize) -> PGM_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <PGM_DATA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - Represents pgm_data%s"]
    #[inline(always)]
    pub fn pgm_data_iter(self) -> crate::ArrayIter<PGM_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20..0x2c - Represents pgm_check_value%s"]
    #[inline(always)]
    pub const fn pgm_check_value(self, n: usize) -> PGM_CHECK_VALUE {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <PGM_CHECK_VALUE>::from_ptr(self.ptr.wrapping_add(32 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x2c - Represents pgm_check_value%s"]
    #[inline(always)]
    pub fn pgm_check_value_iter(self) -> crate::ArrayIter<PGM_CHECK_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 4, 3) }
    }
    #[doc = "0x2c - Represents rd_wr_dis"]
    #[inline(always)]
    pub const fn rd_wr_dis(self) -> RD_WR_DIS {
        unsafe { <RD_WR_DIS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Represents rd_repeat_data"]
    #[inline(always)]
    pub const fn rd_repeat_data0(self) -> RD_REPEAT_DATA0 {
        unsafe { <RD_REPEAT_DATA0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Represents rd_repeat_data"]
    #[inline(always)]
    pub const fn rd_repeat_data1(self) -> RD_REPEAT_DATA1 {
        unsafe { <RD_REPEAT_DATA1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Represents rd_repeat_data"]
    #[inline(always)]
    pub const fn rd_repeat_data2(self) -> RD_REPEAT_DATA2 {
        unsafe { <RD_REPEAT_DATA2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Represents rd_repeat_data"]
    #[inline(always)]
    pub const fn rd_repeat_data3(self) -> RD_REPEAT_DATA3 {
        unsafe { <RD_REPEAT_DATA3>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Represents rd_repeat_data"]
    #[inline(always)]
    pub const fn rd_repeat_data4(self) -> RD_REPEAT_DATA4 {
        unsafe { <RD_REPEAT_DATA4>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys0(self) -> RD_MAC_SYS0 {
        unsafe { <RD_MAC_SYS0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys1(self) -> RD_MAC_SYS1 {
        unsafe { <RD_MAC_SYS1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys2(self) -> RD_MAC_SYS2 {
        unsafe { <RD_MAC_SYS2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys3(self) -> RD_MAC_SYS3 {
        unsafe { <RD_MAC_SYS3>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys4(self) -> RD_MAC_SYS4 {
        unsafe { <RD_MAC_SYS4>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Represents rd_mac_sys"]
    #[inline(always)]
    pub const fn rd_mac_sys5(self) -> RD_MAC_SYS5 {
        unsafe { <RD_MAC_SYS5>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c..0x7c - Represents rd_sys_part1_data%s"]
    #[inline(always)]
    pub const fn rd_sys_part1_data(self, n: usize) -> RD_SYS_PART1_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_SYS_PART1_DATA>::from_ptr(self.ptr.wrapping_add(92 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x7c - Represents rd_sys_part1_data%s"]
    #[inline(always)]
    pub fn rd_sys_part1_data_iter(self) -> crate::ArrayIter<RD_SYS_PART1_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 4, 8) }
    }
    #[doc = "0x7c..0x9c - Represents rd_usr_data%s"]
    #[inline(always)]
    pub const fn rd_usr_data(self, n: usize) -> RD_USR_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_USR_DATA>::from_ptr(self.ptr.wrapping_add(124 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x7c..0x9c - Represents rd_usr_data%s"]
    #[inline(always)]
    pub fn rd_usr_data_iter(self) -> crate::ArrayIter<RD_USR_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(124), 4, 8) }
    }
    #[doc = "0x9c..0xbc - Represents rd_key0_data%s"]
    #[inline(always)]
    pub const fn rd_key0_data(self, n: usize) -> RD_KEY0_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY0_DATA>::from_ptr(self.ptr.wrapping_add(156 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x9c..0xbc - Represents rd_key0_data%s"]
    #[inline(always)]
    pub fn rd_key0_data_iter(self) -> crate::ArrayIter<RD_KEY0_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(156), 4, 8) }
    }
    #[doc = "0xbc..0xdc - Represents rd_key1_data%s"]
    #[inline(always)]
    pub const fn rd_key1_data(self, n: usize) -> RD_KEY1_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY1_DATA>::from_ptr(self.ptr.wrapping_add(188 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xbc..0xdc - Represents rd_key1_data%s"]
    #[inline(always)]
    pub fn rd_key1_data_iter(self) -> crate::ArrayIter<RD_KEY1_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(188), 4, 8) }
    }
    #[doc = "0xdc..0xfc - Represents rd_key2_data%s"]
    #[inline(always)]
    pub const fn rd_key2_data(self, n: usize) -> RD_KEY2_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY2_DATA>::from_ptr(self.ptr.wrapping_add(220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xdc..0xfc - Represents rd_key2_data%s"]
    #[inline(always)]
    pub fn rd_key2_data_iter(self) -> crate::ArrayIter<RD_KEY2_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(220), 4, 8) }
    }
    #[doc = "0xfc..0x11c - Represents rd_key3_data%s"]
    #[inline(always)]
    pub const fn rd_key3_data(self, n: usize) -> RD_KEY3_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY3_DATA>::from_ptr(self.ptr.wrapping_add(252 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xfc..0x11c - Represents rd_key3_data%s"]
    #[inline(always)]
    pub fn rd_key3_data_iter(self) -> crate::ArrayIter<RD_KEY3_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(252), 4, 8) }
    }
    #[doc = "0x11c..0x13c - Represents rd_key4_data%s"]
    #[inline(always)]
    pub const fn rd_key4_data(self, n: usize) -> RD_KEY4_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY4_DATA>::from_ptr(self.ptr.wrapping_add(284 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c..0x13c - Represents rd_key4_data%s"]
    #[inline(always)]
    pub fn rd_key4_data_iter(self) -> crate::ArrayIter<RD_KEY4_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(284), 4, 8) }
    }
    #[doc = "0x13c..0x15c - Represents rd_key5_data%s"]
    #[inline(always)]
    pub const fn rd_key5_data(self, n: usize) -> RD_KEY5_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY5_DATA>::from_ptr(self.ptr.wrapping_add(316 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x13c..0x15c - Represents rd_key5_data%s"]
    #[inline(always)]
    pub fn rd_key5_data_iter(self) -> crate::ArrayIter<RD_KEY5_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(316), 4, 8) }
    }
    #[doc = "0x15c - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data0(self) -> RD_SYS_PART2_DATA0 {
        unsafe { <RD_SYS_PART2_DATA0>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data1(self) -> RD_SYS_PART2_DATA1 {
        unsafe { <RD_SYS_PART2_DATA1>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data2(self) -> RD_SYS_PART2_DATA2 {
        unsafe { <RD_SYS_PART2_DATA2>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data3(self) -> RD_SYS_PART2_DATA3 {
        unsafe { <RD_SYS_PART2_DATA3>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data4(self) -> RD_SYS_PART2_DATA4 {
        unsafe { <RD_SYS_PART2_DATA4>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data5(self) -> RD_SYS_PART2_DATA5 {
        unsafe { <RD_SYS_PART2_DATA5>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data6(self) -> RD_SYS_PART2_DATA6 {
        unsafe { <RD_SYS_PART2_DATA6>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Represents rd_sys_part2_data"]
    #[inline(always)]
    pub const fn rd_sys_part2_data7(self) -> RD_SYS_PART2_DATA7 {
        unsafe { <RD_SYS_PART2_DATA7>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - Represents rd_repeat_data_err"]
    #[inline(always)]
    pub const fn rd_repeat_data_err0(self) -> RD_REPEAT_DATA_ERR0 {
        unsafe { <RD_REPEAT_DATA_ERR0>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - Represents rd_repeat_data_err"]
    #[inline(always)]
    pub const fn rd_repeat_data_err1(self) -> RD_REPEAT_DATA_ERR1 {
        unsafe { <RD_REPEAT_DATA_ERR1>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - Represents rd_repeat_data_err"]
    #[inline(always)]
    pub const fn rd_repeat_data_err2(self) -> RD_REPEAT_DATA_ERR2 {
        unsafe { <RD_REPEAT_DATA_ERR2>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - Represents rd_repeat_data_err"]
    #[inline(always)]
    pub const fn rd_repeat_data_err3(self) -> RD_REPEAT_DATA_ERR3 {
        unsafe { <RD_REPEAT_DATA_ERR3>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - Represents rd_repeat_data_err"]
    #[inline(always)]
    pub const fn rd_repeat_data_err4(self) -> RD_REPEAT_DATA_ERR4 {
        unsafe { <RD_REPEAT_DATA_ERR4>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x1b0 - eFuse status register."]
    #[inline(always)]
    pub const fn ecdsa(self) -> ECDSA {
        unsafe { <ECDSA>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1c0 - Represents rd_rs_data_err"]
    #[inline(always)]
    pub const fn rd_rs_data_err0(self) -> RD_RS_DATA_ERR0 {
        unsafe { <RD_RS_DATA_ERR0>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - Represents rd_rs_data_err"]
    #[inline(always)]
    pub const fn rd_rs_data_err1(self) -> RD_RS_DATA_ERR1 {
        unsafe { <RD_RS_DATA_ERR1>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - eFuse clcok configuration register."]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - eFuse operation mode configuraiton register"]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - eFuse status register."]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - eFuse command register."]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - eFuse raw interrupt register."]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - eFuse interrupt status register."]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - eFuse interrupt enable register."]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - eFuse interrupt clear register."]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - Controls the eFuse programming voltage."]
    #[inline(always)]
    pub const fn dac_conf(self) -> DAC_CONF {
        unsafe { <DAC_CONF>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - Configures read timing parameters."]
    #[inline(always)]
    pub const fn rd_tim_conf(self) -> RD_TIM_CONF {
        unsafe { <RD_TIM_CONF>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - Configurarion register 1 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf1(self) -> WR_TIM_CONF1 {
        unsafe { <WR_TIM_CONF1>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - Configurarion register 2 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf2(self) -> WR_TIM_CONF2 {
        unsafe { <WR_TIM_CONF2>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - Configurarion register0 of eFuse programming time parameters and rs bypass operation."]
    #[inline(always)]
    pub const fn wr_tim_conf0_rs_bypass(self) -> WR_TIM_CONF0_RS_BYPASS {
        unsafe { <WR_TIM_CONF0_RS_BYPASS>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - eFuse version register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x800 - eFuse apb2otp block0 data register1."]
    #[inline(always)]
    pub const fn apb2otp_wr_dis(self) -> APB2OTP_WR_DIS {
        unsafe { <APB2OTP_WR_DIS>::from_ptr(self.ptr.wrapping_add(2048).cast()) }
    }
    #[doc = "0x804 - eFuse apb2otp block0 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup1_w1(self) -> APB2OTP_BLK0_BACKUP1_W1 {
        unsafe { <APB2OTP_BLK0_BACKUP1_W1>::from_ptr(self.ptr.wrapping_add(2052).cast()) }
    }
    #[doc = "0x808 - eFuse apb2otp block0 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup1_w2(self) -> APB2OTP_BLK0_BACKUP1_W2 {
        unsafe { <APB2OTP_BLK0_BACKUP1_W2>::from_ptr(self.ptr.wrapping_add(2056).cast()) }
    }
    #[doc = "0x80c - eFuse apb2otp block0 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup1_w3(self) -> APB2OTP_BLK0_BACKUP1_W3 {
        unsafe { <APB2OTP_BLK0_BACKUP1_W3>::from_ptr(self.ptr.wrapping_add(2060).cast()) }
    }
    #[doc = "0x810 - eFuse apb2otp block0 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup1_w4(self) -> APB2OTP_BLK0_BACKUP1_W4 {
        unsafe { <APB2OTP_BLK0_BACKUP1_W4>::from_ptr(self.ptr.wrapping_add(2064).cast()) }
    }
    #[doc = "0x814 - eFuse apb2otp block0 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup1_w5(self) -> APB2OTP_BLK0_BACKUP1_W5 {
        unsafe { <APB2OTP_BLK0_BACKUP1_W5>::from_ptr(self.ptr.wrapping_add(2068).cast()) }
    }
    #[doc = "0x818 - eFuse apb2otp block0 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup2_w1(self) -> APB2OTP_BLK0_BACKUP2_W1 {
        unsafe { <APB2OTP_BLK0_BACKUP2_W1>::from_ptr(self.ptr.wrapping_add(2072).cast()) }
    }
    #[doc = "0x81c - eFuse apb2otp block0 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup2_w2(self) -> APB2OTP_BLK0_BACKUP2_W2 {
        unsafe { <APB2OTP_BLK0_BACKUP2_W2>::from_ptr(self.ptr.wrapping_add(2076).cast()) }
    }
    #[doc = "0x820 - eFuse apb2otp block0 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup2_w3(self) -> APB2OTP_BLK0_BACKUP2_W3 {
        unsafe { <APB2OTP_BLK0_BACKUP2_W3>::from_ptr(self.ptr.wrapping_add(2080).cast()) }
    }
    #[doc = "0x824 - eFuse apb2otp block0 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup2_w4(self) -> APB2OTP_BLK0_BACKUP2_W4 {
        unsafe { <APB2OTP_BLK0_BACKUP2_W4>::from_ptr(self.ptr.wrapping_add(2084).cast()) }
    }
    #[doc = "0x828 - eFuse apb2otp block0 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup2_w5(self) -> APB2OTP_BLK0_BACKUP2_W5 {
        unsafe { <APB2OTP_BLK0_BACKUP2_W5>::from_ptr(self.ptr.wrapping_add(2088).cast()) }
    }
    #[doc = "0x82c - eFuse apb2otp block0 data register12."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup3_w1(self) -> APB2OTP_BLK0_BACKUP3_W1 {
        unsafe { <APB2OTP_BLK0_BACKUP3_W1>::from_ptr(self.ptr.wrapping_add(2092).cast()) }
    }
    #[doc = "0x830 - eFuse apb2otp block0 data register13."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup3_w2(self) -> APB2OTP_BLK0_BACKUP3_W2 {
        unsafe { <APB2OTP_BLK0_BACKUP3_W2>::from_ptr(self.ptr.wrapping_add(2096).cast()) }
    }
    #[doc = "0x834 - eFuse apb2otp block0 data register14."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup3_w3(self) -> APB2OTP_BLK0_BACKUP3_W3 {
        unsafe { <APB2OTP_BLK0_BACKUP3_W3>::from_ptr(self.ptr.wrapping_add(2100).cast()) }
    }
    #[doc = "0x838 - eFuse apb2otp block0 data register15."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup3_w4(self) -> APB2OTP_BLK0_BACKUP3_W4 {
        unsafe { <APB2OTP_BLK0_BACKUP3_W4>::from_ptr(self.ptr.wrapping_add(2104).cast()) }
    }
    #[doc = "0x83c - eFuse apb2otp block0 data register16."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup3_w5(self) -> APB2OTP_BLK0_BACKUP3_W5 {
        unsafe { <APB2OTP_BLK0_BACKUP3_W5>::from_ptr(self.ptr.wrapping_add(2108).cast()) }
    }
    #[doc = "0x840 - eFuse apb2otp block0 data register17."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup4_w1(self) -> APB2OTP_BLK0_BACKUP4_W1 {
        unsafe { <APB2OTP_BLK0_BACKUP4_W1>::from_ptr(self.ptr.wrapping_add(2112).cast()) }
    }
    #[doc = "0x844 - eFuse apb2otp block0 data register18."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup4_w2(self) -> APB2OTP_BLK0_BACKUP4_W2 {
        unsafe { <APB2OTP_BLK0_BACKUP4_W2>::from_ptr(self.ptr.wrapping_add(2116).cast()) }
    }
    #[doc = "0x848 - eFuse apb2otp block0 data register19."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup4_w3(self) -> APB2OTP_BLK0_BACKUP4_W3 {
        unsafe { <APB2OTP_BLK0_BACKUP4_W3>::from_ptr(self.ptr.wrapping_add(2120).cast()) }
    }
    #[doc = "0x84c - eFuse apb2otp block0 data register20."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup4_w4(self) -> APB2OTP_BLK0_BACKUP4_W4 {
        unsafe { <APB2OTP_BLK0_BACKUP4_W4>::from_ptr(self.ptr.wrapping_add(2124).cast()) }
    }
    #[doc = "0x850 - eFuse apb2otp block0 data register21."]
    #[inline(always)]
    pub const fn apb2otp_blk0_backup4_w5(self) -> APB2OTP_BLK0_BACKUP4_W5 {
        unsafe { <APB2OTP_BLK0_BACKUP4_W5>::from_ptr(self.ptr.wrapping_add(2128).cast()) }
    }
    #[doc = "0x854 - eFuse apb2otp block1 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w1(self) -> APB2OTP_BLK1_W1 {
        unsafe { <APB2OTP_BLK1_W1>::from_ptr(self.ptr.wrapping_add(2132).cast()) }
    }
    #[doc = "0x858 - eFuse apb2otp block1 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w2(self) -> APB2OTP_BLK1_W2 {
        unsafe { <APB2OTP_BLK1_W2>::from_ptr(self.ptr.wrapping_add(2136).cast()) }
    }
    #[doc = "0x85c - eFuse apb2otp block1 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w3(self) -> APB2OTP_BLK1_W3 {
        unsafe { <APB2OTP_BLK1_W3>::from_ptr(self.ptr.wrapping_add(2140).cast()) }
    }
    #[doc = "0x860 - eFuse apb2otp block1 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w4(self) -> APB2OTP_BLK1_W4 {
        unsafe { <APB2OTP_BLK1_W4>::from_ptr(self.ptr.wrapping_add(2144).cast()) }
    }
    #[doc = "0x864 - eFuse apb2otp block1 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w5(self) -> APB2OTP_BLK1_W5 {
        unsafe { <APB2OTP_BLK1_W5>::from_ptr(self.ptr.wrapping_add(2148).cast()) }
    }
    #[doc = "0x868 - eFuse apb2otp block1 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w6(self) -> APB2OTP_BLK1_W6 {
        unsafe { <APB2OTP_BLK1_W6>::from_ptr(self.ptr.wrapping_add(2152).cast()) }
    }
    #[doc = "0x86c - eFuse apb2otp block1 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w7(self) -> APB2OTP_BLK1_W7 {
        unsafe { <APB2OTP_BLK1_W7>::from_ptr(self.ptr.wrapping_add(2156).cast()) }
    }
    #[doc = "0x870 - eFuse apb2otp block1 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w8(self) -> APB2OTP_BLK1_W8 {
        unsafe { <APB2OTP_BLK1_W8>::from_ptr(self.ptr.wrapping_add(2160).cast()) }
    }
    #[doc = "0x874 - eFuse apb2otp block1 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk1_w9(self) -> APB2OTP_BLK1_W9 {
        unsafe { <APB2OTP_BLK1_W9>::from_ptr(self.ptr.wrapping_add(2164).cast()) }
    }
    #[doc = "0x878 - eFuse apb2otp block2 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w1(self) -> APB2OTP_BLK2_W1 {
        unsafe { <APB2OTP_BLK2_W1>::from_ptr(self.ptr.wrapping_add(2168).cast()) }
    }
    #[doc = "0x87c - eFuse apb2otp block2 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w2(self) -> APB2OTP_BLK2_W2 {
        unsafe { <APB2OTP_BLK2_W2>::from_ptr(self.ptr.wrapping_add(2172).cast()) }
    }
    #[doc = "0x880 - eFuse apb2otp block2 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w3(self) -> APB2OTP_BLK2_W3 {
        unsafe { <APB2OTP_BLK2_W3>::from_ptr(self.ptr.wrapping_add(2176).cast()) }
    }
    #[doc = "0x884 - eFuse apb2otp block2 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w4(self) -> APB2OTP_BLK2_W4 {
        unsafe { <APB2OTP_BLK2_W4>::from_ptr(self.ptr.wrapping_add(2180).cast()) }
    }
    #[doc = "0x888 - eFuse apb2otp block2 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w5(self) -> APB2OTP_BLK2_W5 {
        unsafe { <APB2OTP_BLK2_W5>::from_ptr(self.ptr.wrapping_add(2184).cast()) }
    }
    #[doc = "0x88c - eFuse apb2otp block2 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w6(self) -> APB2OTP_BLK2_W6 {
        unsafe { <APB2OTP_BLK2_W6>::from_ptr(self.ptr.wrapping_add(2188).cast()) }
    }
    #[doc = "0x890 - eFuse apb2otp block2 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w7(self) -> APB2OTP_BLK2_W7 {
        unsafe { <APB2OTP_BLK2_W7>::from_ptr(self.ptr.wrapping_add(2192).cast()) }
    }
    #[doc = "0x894 - eFuse apb2otp block2 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w8(self) -> APB2OTP_BLK2_W8 {
        unsafe { <APB2OTP_BLK2_W8>::from_ptr(self.ptr.wrapping_add(2196).cast()) }
    }
    #[doc = "0x898 - eFuse apb2otp block2 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w9(self) -> APB2OTP_BLK2_W9 {
        unsafe { <APB2OTP_BLK2_W9>::from_ptr(self.ptr.wrapping_add(2200).cast()) }
    }
    #[doc = "0x89c - eFuse apb2otp block2 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w10(self) -> APB2OTP_BLK2_W10 {
        unsafe { <APB2OTP_BLK2_W10>::from_ptr(self.ptr.wrapping_add(2204).cast()) }
    }
    #[doc = "0x8a0 - eFuse apb2otp block2 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk2_w11(self) -> APB2OTP_BLK2_W11 {
        unsafe { <APB2OTP_BLK2_W11>::from_ptr(self.ptr.wrapping_add(2208).cast()) }
    }
    #[doc = "0x8a4 - eFuse apb2otp block3 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w1(self) -> APB2OTP_BLK3_W1 {
        unsafe { <APB2OTP_BLK3_W1>::from_ptr(self.ptr.wrapping_add(2212).cast()) }
    }
    #[doc = "0x8a8 - eFuse apb2otp block3 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w2(self) -> APB2OTP_BLK3_W2 {
        unsafe { <APB2OTP_BLK3_W2>::from_ptr(self.ptr.wrapping_add(2216).cast()) }
    }
    #[doc = "0x8ac - eFuse apb2otp block3 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w3(self) -> APB2OTP_BLK3_W3 {
        unsafe { <APB2OTP_BLK3_W3>::from_ptr(self.ptr.wrapping_add(2220).cast()) }
    }
    #[doc = "0x8b0 - eFuse apb2otp block3 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w4(self) -> APB2OTP_BLK3_W4 {
        unsafe { <APB2OTP_BLK3_W4>::from_ptr(self.ptr.wrapping_add(2224).cast()) }
    }
    #[doc = "0x8b4 - eFuse apb2otp block3 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w5(self) -> APB2OTP_BLK3_W5 {
        unsafe { <APB2OTP_BLK3_W5>::from_ptr(self.ptr.wrapping_add(2228).cast()) }
    }
    #[doc = "0x8b8 - eFuse apb2otp block3 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w6(self) -> APB2OTP_BLK3_W6 {
        unsafe { <APB2OTP_BLK3_W6>::from_ptr(self.ptr.wrapping_add(2232).cast()) }
    }
    #[doc = "0x8bc - eFuse apb2otp block3 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w7(self) -> APB2OTP_BLK3_W7 {
        unsafe { <APB2OTP_BLK3_W7>::from_ptr(self.ptr.wrapping_add(2236).cast()) }
    }
    #[doc = "0x8c0 - eFuse apb2otp block3 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w8(self) -> APB2OTP_BLK3_W8 {
        unsafe { <APB2OTP_BLK3_W8>::from_ptr(self.ptr.wrapping_add(2240).cast()) }
    }
    #[doc = "0x8c4 - eFuse apb2otp block3 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w9(self) -> APB2OTP_BLK3_W9 {
        unsafe { <APB2OTP_BLK3_W9>::from_ptr(self.ptr.wrapping_add(2244).cast()) }
    }
    #[doc = "0x8c8 - eFuse apb2otp block3 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w10(self) -> APB2OTP_BLK3_W10 {
        unsafe { <APB2OTP_BLK3_W10>::from_ptr(self.ptr.wrapping_add(2248).cast()) }
    }
    #[doc = "0x8cc - eFuse apb2otp block3 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk3_w11(self) -> APB2OTP_BLK3_W11 {
        unsafe { <APB2OTP_BLK3_W11>::from_ptr(self.ptr.wrapping_add(2252).cast()) }
    }
    #[doc = "0x8d0 - eFuse apb2otp block4 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w1(self) -> APB2OTP_BLK4_W1 {
        unsafe { <APB2OTP_BLK4_W1>::from_ptr(self.ptr.wrapping_add(2256).cast()) }
    }
    #[doc = "0x8d4 - eFuse apb2otp block4 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w2(self) -> APB2OTP_BLK4_W2 {
        unsafe { <APB2OTP_BLK4_W2>::from_ptr(self.ptr.wrapping_add(2260).cast()) }
    }
    #[doc = "0x8d8 - eFuse apb2otp block4 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w3(self) -> APB2OTP_BLK4_W3 {
        unsafe { <APB2OTP_BLK4_W3>::from_ptr(self.ptr.wrapping_add(2264).cast()) }
    }
    #[doc = "0x8dc - eFuse apb2otp block4 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w4(self) -> APB2OTP_BLK4_W4 {
        unsafe { <APB2OTP_BLK4_W4>::from_ptr(self.ptr.wrapping_add(2268).cast()) }
    }
    #[doc = "0x8e0 - eFuse apb2otp block4 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w5(self) -> APB2OTP_BLK4_W5 {
        unsafe { <APB2OTP_BLK4_W5>::from_ptr(self.ptr.wrapping_add(2272).cast()) }
    }
    #[doc = "0x8e4 - eFuse apb2otp block4 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w6(self) -> APB2OTP_BLK4_W6 {
        unsafe { <APB2OTP_BLK4_W6>::from_ptr(self.ptr.wrapping_add(2276).cast()) }
    }
    #[doc = "0x8e8 - eFuse apb2otp block4 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w7(self) -> APB2OTP_BLK4_W7 {
        unsafe { <APB2OTP_BLK4_W7>::from_ptr(self.ptr.wrapping_add(2280).cast()) }
    }
    #[doc = "0x8ec - eFuse apb2otp block4 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w8(self) -> APB2OTP_BLK4_W8 {
        unsafe { <APB2OTP_BLK4_W8>::from_ptr(self.ptr.wrapping_add(2284).cast()) }
    }
    #[doc = "0x8f0 - eFuse apb2otp block4 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w9(self) -> APB2OTP_BLK4_W9 {
        unsafe { <APB2OTP_BLK4_W9>::from_ptr(self.ptr.wrapping_add(2288).cast()) }
    }
    #[doc = "0x8f4 - eFuse apb2otp block4 data registe10."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w10(self) -> APB2OTP_BLK4_W10 {
        unsafe { <APB2OTP_BLK4_W10>::from_ptr(self.ptr.wrapping_add(2292).cast()) }
    }
    #[doc = "0x8f8 - eFuse apb2otp block4 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk4_w11(self) -> APB2OTP_BLK4_W11 {
        unsafe { <APB2OTP_BLK4_W11>::from_ptr(self.ptr.wrapping_add(2296).cast()) }
    }
    #[doc = "0x8fc - eFuse apb2otp block5 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w1(self) -> APB2OTP_BLK5_W1 {
        unsafe { <APB2OTP_BLK5_W1>::from_ptr(self.ptr.wrapping_add(2300).cast()) }
    }
    #[doc = "0x900 - eFuse apb2otp block5 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w2(self) -> APB2OTP_BLK5_W2 {
        unsafe { <APB2OTP_BLK5_W2>::from_ptr(self.ptr.wrapping_add(2304).cast()) }
    }
    #[doc = "0x904 - eFuse apb2otp block5 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w3(self) -> APB2OTP_BLK5_W3 {
        unsafe { <APB2OTP_BLK5_W3>::from_ptr(self.ptr.wrapping_add(2308).cast()) }
    }
    #[doc = "0x908 - eFuse apb2otp block5 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w4(self) -> APB2OTP_BLK5_W4 {
        unsafe { <APB2OTP_BLK5_W4>::from_ptr(self.ptr.wrapping_add(2312).cast()) }
    }
    #[doc = "0x90c - eFuse apb2otp block5 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w5(self) -> APB2OTP_BLK5_W5 {
        unsafe { <APB2OTP_BLK5_W5>::from_ptr(self.ptr.wrapping_add(2316).cast()) }
    }
    #[doc = "0x910 - eFuse apb2otp block5 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w6(self) -> APB2OTP_BLK5_W6 {
        unsafe { <APB2OTP_BLK5_W6>::from_ptr(self.ptr.wrapping_add(2320).cast()) }
    }
    #[doc = "0x914 - eFuse apb2otp block5 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w7(self) -> APB2OTP_BLK5_W7 {
        unsafe { <APB2OTP_BLK5_W7>::from_ptr(self.ptr.wrapping_add(2324).cast()) }
    }
    #[doc = "0x918 - eFuse apb2otp block5 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w8(self) -> APB2OTP_BLK5_W8 {
        unsafe { <APB2OTP_BLK5_W8>::from_ptr(self.ptr.wrapping_add(2328).cast()) }
    }
    #[doc = "0x91c - eFuse apb2otp block5 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w9(self) -> APB2OTP_BLK5_W9 {
        unsafe { <APB2OTP_BLK5_W9>::from_ptr(self.ptr.wrapping_add(2332).cast()) }
    }
    #[doc = "0x920 - eFuse apb2otp block5 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w10(self) -> APB2OTP_BLK5_W10 {
        unsafe { <APB2OTP_BLK5_W10>::from_ptr(self.ptr.wrapping_add(2336).cast()) }
    }
    #[doc = "0x924 - eFuse apb2otp block5 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk5_w11(self) -> APB2OTP_BLK5_W11 {
        unsafe { <APB2OTP_BLK5_W11>::from_ptr(self.ptr.wrapping_add(2340).cast()) }
    }
    #[doc = "0x928 - eFuse apb2otp block6 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w1(self) -> APB2OTP_BLK6_W1 {
        unsafe { <APB2OTP_BLK6_W1>::from_ptr(self.ptr.wrapping_add(2344).cast()) }
    }
    #[doc = "0x92c - eFuse apb2otp block6 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w2(self) -> APB2OTP_BLK6_W2 {
        unsafe { <APB2OTP_BLK6_W2>::from_ptr(self.ptr.wrapping_add(2348).cast()) }
    }
    #[doc = "0x930 - eFuse apb2otp block6 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w3(self) -> APB2OTP_BLK6_W3 {
        unsafe { <APB2OTP_BLK6_W3>::from_ptr(self.ptr.wrapping_add(2352).cast()) }
    }
    #[doc = "0x934 - eFuse apb2otp block6 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w4(self) -> APB2OTP_BLK6_W4 {
        unsafe { <APB2OTP_BLK6_W4>::from_ptr(self.ptr.wrapping_add(2356).cast()) }
    }
    #[doc = "0x938 - eFuse apb2otp block6 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w5(self) -> APB2OTP_BLK6_W5 {
        unsafe { <APB2OTP_BLK6_W5>::from_ptr(self.ptr.wrapping_add(2360).cast()) }
    }
    #[doc = "0x93c - eFuse apb2otp block6 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w6(self) -> APB2OTP_BLK6_W6 {
        unsafe { <APB2OTP_BLK6_W6>::from_ptr(self.ptr.wrapping_add(2364).cast()) }
    }
    #[doc = "0x940 - eFuse apb2otp block6 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w7(self) -> APB2OTP_BLK6_W7 {
        unsafe { <APB2OTP_BLK6_W7>::from_ptr(self.ptr.wrapping_add(2368).cast()) }
    }
    #[doc = "0x944 - eFuse apb2otp block6 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w8(self) -> APB2OTP_BLK6_W8 {
        unsafe { <APB2OTP_BLK6_W8>::from_ptr(self.ptr.wrapping_add(2372).cast()) }
    }
    #[doc = "0x948 - eFuse apb2otp block6 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w9(self) -> APB2OTP_BLK6_W9 {
        unsafe { <APB2OTP_BLK6_W9>::from_ptr(self.ptr.wrapping_add(2376).cast()) }
    }
    #[doc = "0x94c - eFuse apb2otp block6 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w10(self) -> APB2OTP_BLK6_W10 {
        unsafe { <APB2OTP_BLK6_W10>::from_ptr(self.ptr.wrapping_add(2380).cast()) }
    }
    #[doc = "0x950 - eFuse apb2otp block6 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk6_w11(self) -> APB2OTP_BLK6_W11 {
        unsafe { <APB2OTP_BLK6_W11>::from_ptr(self.ptr.wrapping_add(2384).cast()) }
    }
    #[doc = "0x954 - eFuse apb2otp block7 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w1(self) -> APB2OTP_BLK7_W1 {
        unsafe { <APB2OTP_BLK7_W1>::from_ptr(self.ptr.wrapping_add(2388).cast()) }
    }
    #[doc = "0x958 - eFuse apb2otp block7 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w2(self) -> APB2OTP_BLK7_W2 {
        unsafe { <APB2OTP_BLK7_W2>::from_ptr(self.ptr.wrapping_add(2392).cast()) }
    }
    #[doc = "0x95c - eFuse apb2otp block7 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w3(self) -> APB2OTP_BLK7_W3 {
        unsafe { <APB2OTP_BLK7_W3>::from_ptr(self.ptr.wrapping_add(2396).cast()) }
    }
    #[doc = "0x960 - eFuse apb2otp block7 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w4(self) -> APB2OTP_BLK7_W4 {
        unsafe { <APB2OTP_BLK7_W4>::from_ptr(self.ptr.wrapping_add(2400).cast()) }
    }
    #[doc = "0x964 - eFuse apb2otp block7 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w5(self) -> APB2OTP_BLK7_W5 {
        unsafe { <APB2OTP_BLK7_W5>::from_ptr(self.ptr.wrapping_add(2404).cast()) }
    }
    #[doc = "0x968 - eFuse apb2otp block7 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w6(self) -> APB2OTP_BLK7_W6 {
        unsafe { <APB2OTP_BLK7_W6>::from_ptr(self.ptr.wrapping_add(2408).cast()) }
    }
    #[doc = "0x96c - eFuse apb2otp block7 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w7(self) -> APB2OTP_BLK7_W7 {
        unsafe { <APB2OTP_BLK7_W7>::from_ptr(self.ptr.wrapping_add(2412).cast()) }
    }
    #[doc = "0x970 - eFuse apb2otp block7 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w8(self) -> APB2OTP_BLK7_W8 {
        unsafe { <APB2OTP_BLK7_W8>::from_ptr(self.ptr.wrapping_add(2416).cast()) }
    }
    #[doc = "0x974 - eFuse apb2otp block7 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w9(self) -> APB2OTP_BLK7_W9 {
        unsafe { <APB2OTP_BLK7_W9>::from_ptr(self.ptr.wrapping_add(2420).cast()) }
    }
    #[doc = "0x978 - eFuse apb2otp block7 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w10(self) -> APB2OTP_BLK7_W10 {
        unsafe { <APB2OTP_BLK7_W10>::from_ptr(self.ptr.wrapping_add(2424).cast()) }
    }
    #[doc = "0x97c - eFuse apb2otp block7 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk7_w11(self) -> APB2OTP_BLK7_W11 {
        unsafe { <APB2OTP_BLK7_W11>::from_ptr(self.ptr.wrapping_add(2428).cast()) }
    }
    #[doc = "0x980 - eFuse apb2otp block8 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w1(self) -> APB2OTP_BLK8_W1 {
        unsafe { <APB2OTP_BLK8_W1>::from_ptr(self.ptr.wrapping_add(2432).cast()) }
    }
    #[doc = "0x984 - eFuse apb2otp block8 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w2(self) -> APB2OTP_BLK8_W2 {
        unsafe { <APB2OTP_BLK8_W2>::from_ptr(self.ptr.wrapping_add(2436).cast()) }
    }
    #[doc = "0x988 - eFuse apb2otp block8 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w3(self) -> APB2OTP_BLK8_W3 {
        unsafe { <APB2OTP_BLK8_W3>::from_ptr(self.ptr.wrapping_add(2440).cast()) }
    }
    #[doc = "0x98c - eFuse apb2otp block8 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w4(self) -> APB2OTP_BLK8_W4 {
        unsafe { <APB2OTP_BLK8_W4>::from_ptr(self.ptr.wrapping_add(2444).cast()) }
    }
    #[doc = "0x990 - eFuse apb2otp block8 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w5(self) -> APB2OTP_BLK8_W5 {
        unsafe { <APB2OTP_BLK8_W5>::from_ptr(self.ptr.wrapping_add(2448).cast()) }
    }
    #[doc = "0x994 - eFuse apb2otp block8 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w6(self) -> APB2OTP_BLK8_W6 {
        unsafe { <APB2OTP_BLK8_W6>::from_ptr(self.ptr.wrapping_add(2452).cast()) }
    }
    #[doc = "0x998 - eFuse apb2otp block8 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w7(self) -> APB2OTP_BLK8_W7 {
        unsafe { <APB2OTP_BLK8_W7>::from_ptr(self.ptr.wrapping_add(2456).cast()) }
    }
    #[doc = "0x99c - eFuse apb2otp block8 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w8(self) -> APB2OTP_BLK8_W8 {
        unsafe { <APB2OTP_BLK8_W8>::from_ptr(self.ptr.wrapping_add(2460).cast()) }
    }
    #[doc = "0x9a0 - eFuse apb2otp block8 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w9(self) -> APB2OTP_BLK8_W9 {
        unsafe { <APB2OTP_BLK8_W9>::from_ptr(self.ptr.wrapping_add(2464).cast()) }
    }
    #[doc = "0x9a4 - eFuse apb2otp block8 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w10(self) -> APB2OTP_BLK8_W10 {
        unsafe { <APB2OTP_BLK8_W10>::from_ptr(self.ptr.wrapping_add(2468).cast()) }
    }
    #[doc = "0x9a8 - eFuse apb2otp block8 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk8_w11(self) -> APB2OTP_BLK8_W11 {
        unsafe { <APB2OTP_BLK8_W11>::from_ptr(self.ptr.wrapping_add(2472).cast()) }
    }
    #[doc = "0x9ac - eFuse apb2otp block9 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w1(self) -> APB2OTP_BLK9_W1 {
        unsafe { <APB2OTP_BLK9_W1>::from_ptr(self.ptr.wrapping_add(2476).cast()) }
    }
    #[doc = "0x9b0 - eFuse apb2otp block9 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w2(self) -> APB2OTP_BLK9_W2 {
        unsafe { <APB2OTP_BLK9_W2>::from_ptr(self.ptr.wrapping_add(2480).cast()) }
    }
    #[doc = "0x9b4 - eFuse apb2otp block9 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w3(self) -> APB2OTP_BLK9_W3 {
        unsafe { <APB2OTP_BLK9_W3>::from_ptr(self.ptr.wrapping_add(2484).cast()) }
    }
    #[doc = "0x9b8 - eFuse apb2otp block9 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w4(self) -> APB2OTP_BLK9_W4 {
        unsafe { <APB2OTP_BLK9_W4>::from_ptr(self.ptr.wrapping_add(2488).cast()) }
    }
    #[doc = "0x9bc - eFuse apb2otp block9 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w5(self) -> APB2OTP_BLK9_W5 {
        unsafe { <APB2OTP_BLK9_W5>::from_ptr(self.ptr.wrapping_add(2492).cast()) }
    }
    #[doc = "0x9c0 - eFuse apb2otp block9 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w6(self) -> APB2OTP_BLK9_W6 {
        unsafe { <APB2OTP_BLK9_W6>::from_ptr(self.ptr.wrapping_add(2496).cast()) }
    }
    #[doc = "0x9c4 - eFuse apb2otp block9 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w7(self) -> APB2OTP_BLK9_W7 {
        unsafe { <APB2OTP_BLK9_W7>::from_ptr(self.ptr.wrapping_add(2500).cast()) }
    }
    #[doc = "0x9c8 - eFuse apb2otp block9 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w8(self) -> APB2OTP_BLK9_W8 {
        unsafe { <APB2OTP_BLK9_W8>::from_ptr(self.ptr.wrapping_add(2504).cast()) }
    }
    #[doc = "0x9cc - eFuse apb2otp block9 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w9(self) -> APB2OTP_BLK9_W9 {
        unsafe { <APB2OTP_BLK9_W9>::from_ptr(self.ptr.wrapping_add(2508).cast()) }
    }
    #[doc = "0x9d0 - eFuse apb2otp block9 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w10(self) -> APB2OTP_BLK9_W10 {
        unsafe { <APB2OTP_BLK9_W10>::from_ptr(self.ptr.wrapping_add(2512).cast()) }
    }
    #[doc = "0x9d4 - eFuse apb2otp block9 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk9_w11(self) -> APB2OTP_BLK9_W11 {
        unsafe { <APB2OTP_BLK9_W11>::from_ptr(self.ptr.wrapping_add(2516).cast()) }
    }
    #[doc = "0x9d8 - eFuse apb2otp block10 data register1."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w1(self) -> APB2OTP_BLK10_W1 {
        unsafe { <APB2OTP_BLK10_W1>::from_ptr(self.ptr.wrapping_add(2520).cast()) }
    }
    #[doc = "0x9dc - eFuse apb2otp block10 data register2."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w2(self) -> APB2OTP_BLK10_W2 {
        unsafe { <APB2OTP_BLK10_W2>::from_ptr(self.ptr.wrapping_add(2524).cast()) }
    }
    #[doc = "0x9e0 - eFuse apb2otp block10 data register3."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w3(self) -> APB2OTP_BLK10_W3 {
        unsafe { <APB2OTP_BLK10_W3>::from_ptr(self.ptr.wrapping_add(2528).cast()) }
    }
    #[doc = "0x9e4 - eFuse apb2otp block10 data register4."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w4(self) -> APB2OTP_BLK10_W4 {
        unsafe { <APB2OTP_BLK10_W4>::from_ptr(self.ptr.wrapping_add(2532).cast()) }
    }
    #[doc = "0x9e8 - eFuse apb2otp block10 data register5."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w5(self) -> APB2OTP_BLK10_W5 {
        unsafe { <APB2OTP_BLK10_W5>::from_ptr(self.ptr.wrapping_add(2536).cast()) }
    }
    #[doc = "0x9ec - eFuse apb2otp block10 data register6."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w6(self) -> APB2OTP_BLK10_W6 {
        unsafe { <APB2OTP_BLK10_W6>::from_ptr(self.ptr.wrapping_add(2540).cast()) }
    }
    #[doc = "0x9f0 - eFuse apb2otp block10 data register7."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w7(self) -> APB2OTP_BLK10_W7 {
        unsafe { <APB2OTP_BLK10_W7>::from_ptr(self.ptr.wrapping_add(2544).cast()) }
    }
    #[doc = "0x9f4 - eFuse apb2otp block10 data register8."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w8(self) -> APB2OTP_BLK10_W8 {
        unsafe { <APB2OTP_BLK10_W8>::from_ptr(self.ptr.wrapping_add(2548).cast()) }
    }
    #[doc = "0x9f8 - eFuse apb2otp block10 data register9."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w9(self) -> APB2OTP_BLK10_W9 {
        unsafe { <APB2OTP_BLK10_W9>::from_ptr(self.ptr.wrapping_add(2552).cast()) }
    }
    #[doc = "0x9fc - eFuse apb2otp block10 data register10."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w10(self) -> APB2OTP_BLK10_W10 {
        unsafe { <APB2OTP_BLK10_W10>::from_ptr(self.ptr.wrapping_add(2556).cast()) }
    }
    #[doc = "0xa00 - eFuse apb2otp block10 data register11."]
    #[inline(always)]
    pub const fn apb2otp_blk10_w11(self) -> APB2OTP_BLK10_W11 {
        unsafe { <APB2OTP_BLK10_W11>::from_ptr(self.ptr.wrapping_add(2560).cast()) }
    }
    #[doc = "0xa08 - eFuse apb2otp enable configuration register."]
    #[inline(always)]
    pub const fn apb2otp_en(self) -> APB2OTP_EN {
        unsafe { <APB2OTP_EN>::from_ptr(self.ptr.wrapping_add(2568).cast()) }
    }
}
#[doc = "Represents pgm_data%s\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data::R), [`W`](pgm_data::W)."]
pub type PGM_DATA = crate::Reg<pgm_data::PGM_DATA_SPEC>;
#[doc = "Represents pgm_data%s"]
pub mod pgm_data;
#[doc = "Represents pgm_check_value%s\n\nRead-write, reset value `0`. Fields: [`R`](pgm_check_value::R), [`W`](pgm_check_value::W)."]
pub type PGM_CHECK_VALUE = crate::Reg<pgm_check_value::PGM_CHECK_VALUE_SPEC>;
#[doc = "Represents pgm_check_value%s"]
pub mod pgm_check_value;
#[doc = "Represents rd_wr_dis\n\nRead-only, reset value `0`. Fields: [`R`](rd_wr_dis::R)."]
pub type RD_WR_DIS = crate::Reg<rd_wr_dis::RD_WR_DIS_SPEC>;
#[doc = "Represents rd_wr_dis"]
pub mod rd_wr_dis;
#[doc = "Represents rd_repeat_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data0::R)."]
pub type RD_REPEAT_DATA0 = crate::Reg<rd_repeat_data0::RD_REPEAT_DATA0_SPEC>;
#[doc = "Represents rd_repeat_data"]
pub mod rd_repeat_data0;
#[doc = "Represents rd_repeat_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data1::R)."]
pub type RD_REPEAT_DATA1 = crate::Reg<rd_repeat_data1::RD_REPEAT_DATA1_SPEC>;
#[doc = "Represents rd_repeat_data"]
pub mod rd_repeat_data1;
#[doc = "Represents rd_repeat_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data2::R)."]
pub type RD_REPEAT_DATA2 = crate::Reg<rd_repeat_data2::RD_REPEAT_DATA2_SPEC>;
#[doc = "Represents rd_repeat_data"]
pub mod rd_repeat_data2;
#[doc = "Represents rd_repeat_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data3::R)."]
pub type RD_REPEAT_DATA3 = crate::Reg<rd_repeat_data3::RD_REPEAT_DATA3_SPEC>;
#[doc = "Represents rd_repeat_data"]
pub mod rd_repeat_data3;
#[doc = "Represents rd_repeat_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data4::R)."]
pub type RD_REPEAT_DATA4 = crate::Reg<rd_repeat_data4::RD_REPEAT_DATA4_SPEC>;
#[doc = "Represents rd_repeat_data"]
pub mod rd_repeat_data4;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys0::R)."]
pub type RD_MAC_SYS0 = crate::Reg<rd_mac_sys0::RD_MAC_SYS0_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys0;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys1::R)."]
pub type RD_MAC_SYS1 = crate::Reg<rd_mac_sys1::RD_MAC_SYS1_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys1;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys2::R)."]
pub type RD_MAC_SYS2 = crate::Reg<rd_mac_sys2::RD_MAC_SYS2_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys2;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys3::R)."]
pub type RD_MAC_SYS3 = crate::Reg<rd_mac_sys3::RD_MAC_SYS3_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys3;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys4::R)."]
pub type RD_MAC_SYS4 = crate::Reg<rd_mac_sys4::RD_MAC_SYS4_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys4;
#[doc = "Represents rd_mac_sys\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_sys5::R)."]
pub type RD_MAC_SYS5 = crate::Reg<rd_mac_sys5::RD_MAC_SYS5_SPEC>;
#[doc = "Represents rd_mac_sys"]
pub mod rd_mac_sys5;
#[doc = "Represents rd_sys_part1_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data::R)."]
pub type RD_SYS_PART1_DATA = crate::Reg<rd_sys_part1_data::RD_SYS_PART1_DATA_SPEC>;
#[doc = "Represents rd_sys_part1_data%s"]
pub mod rd_sys_part1_data;
#[doc = "Represents rd_usr_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data::R)."]
pub type RD_USR_DATA = crate::Reg<rd_usr_data::RD_USR_DATA_SPEC>;
#[doc = "Represents rd_usr_data%s"]
pub mod rd_usr_data;
#[doc = "Represents rd_key0_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data::R)."]
pub type RD_KEY0_DATA = crate::Reg<rd_key0_data::RD_KEY0_DATA_SPEC>;
#[doc = "Represents rd_key0_data%s"]
pub mod rd_key0_data;
#[doc = "Represents rd_key1_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data::R)."]
pub type RD_KEY1_DATA = crate::Reg<rd_key1_data::RD_KEY1_DATA_SPEC>;
#[doc = "Represents rd_key1_data%s"]
pub mod rd_key1_data;
#[doc = "Represents rd_key2_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data::R)."]
pub type RD_KEY2_DATA = crate::Reg<rd_key2_data::RD_KEY2_DATA_SPEC>;
#[doc = "Represents rd_key2_data%s"]
pub mod rd_key2_data;
#[doc = "Represents rd_key3_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data::R)."]
pub type RD_KEY3_DATA = crate::Reg<rd_key3_data::RD_KEY3_DATA_SPEC>;
#[doc = "Represents rd_key3_data%s"]
pub mod rd_key3_data;
#[doc = "Represents rd_key4_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data::R)."]
pub type RD_KEY4_DATA = crate::Reg<rd_key4_data::RD_KEY4_DATA_SPEC>;
#[doc = "Represents rd_key4_data%s"]
pub mod rd_key4_data;
#[doc = "Represents rd_key5_data%s\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data::R)."]
pub type RD_KEY5_DATA = crate::Reg<rd_key5_data::RD_KEY5_DATA_SPEC>;
#[doc = "Represents rd_key5_data%s"]
pub mod rd_key5_data;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data0::R)."]
pub type RD_SYS_PART2_DATA0 = crate::Reg<rd_sys_part2_data0::RD_SYS_PART2_DATA0_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data0;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data1::R)."]
pub type RD_SYS_PART2_DATA1 = crate::Reg<rd_sys_part2_data1::RD_SYS_PART2_DATA1_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data1;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data2::R)."]
pub type RD_SYS_PART2_DATA2 = crate::Reg<rd_sys_part2_data2::RD_SYS_PART2_DATA2_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data2;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data3::R)."]
pub type RD_SYS_PART2_DATA3 = crate::Reg<rd_sys_part2_data3::RD_SYS_PART2_DATA3_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data3;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data4::R)."]
pub type RD_SYS_PART2_DATA4 = crate::Reg<rd_sys_part2_data4::RD_SYS_PART2_DATA4_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data4;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data5::R)."]
pub type RD_SYS_PART2_DATA5 = crate::Reg<rd_sys_part2_data5::RD_SYS_PART2_DATA5_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data5;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data6::R)."]
pub type RD_SYS_PART2_DATA6 = crate::Reg<rd_sys_part2_data6::RD_SYS_PART2_DATA6_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data6;
#[doc = "Represents rd_sys_part2_data\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data7::R)."]
pub type RD_SYS_PART2_DATA7 = crate::Reg<rd_sys_part2_data7::RD_SYS_PART2_DATA7_SPEC>;
#[doc = "Represents rd_sys_part2_data"]
pub mod rd_sys_part2_data7;
#[doc = "Represents rd_repeat_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data_err0::R)."]
pub type RD_REPEAT_DATA_ERR0 = crate::Reg<rd_repeat_data_err0::RD_REPEAT_DATA_ERR0_SPEC>;
#[doc = "Represents rd_repeat_data_err"]
pub mod rd_repeat_data_err0;
#[doc = "Represents rd_repeat_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data_err1::R)."]
pub type RD_REPEAT_DATA_ERR1 = crate::Reg<rd_repeat_data_err1::RD_REPEAT_DATA_ERR1_SPEC>;
#[doc = "Represents rd_repeat_data_err"]
pub mod rd_repeat_data_err1;
#[doc = "Represents rd_repeat_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data_err2::R)."]
pub type RD_REPEAT_DATA_ERR2 = crate::Reg<rd_repeat_data_err2::RD_REPEAT_DATA_ERR2_SPEC>;
#[doc = "Represents rd_repeat_data_err"]
pub mod rd_repeat_data_err2;
#[doc = "Represents rd_repeat_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data_err3::R)."]
pub type RD_REPEAT_DATA_ERR3 = crate::Reg<rd_repeat_data_err3::RD_REPEAT_DATA_ERR3_SPEC>;
#[doc = "Represents rd_repeat_data_err"]
pub mod rd_repeat_data_err3;
#[doc = "Represents rd_repeat_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data_err4::R)."]
pub type RD_REPEAT_DATA_ERR4 = crate::Reg<rd_repeat_data_err4::RD_REPEAT_DATA_ERR4_SPEC>;
#[doc = "Represents rd_repeat_data_err"]
pub mod rd_repeat_data_err4;
#[doc = "eFuse status register.\n\nRead-write, reset value `0`. Fields: [`R`](ecdsa::R), [`W`](ecdsa::W)."]
pub type ECDSA = crate::Reg<ecdsa::ECDSA_SPEC>;
#[doc = "eFuse status register."]
pub mod ecdsa;
#[doc = "Represents rd_rs_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_rs_data_err0::R)."]
pub type RD_RS_DATA_ERR0 = crate::Reg<rd_rs_data_err0::RD_RS_DATA_ERR0_SPEC>;
#[doc = "Represents rd_rs_data_err"]
pub mod rd_rs_data_err0;
#[doc = "Represents rd_rs_data_err\n\nRead-only, reset value `0`. Fields: [`R`](rd_rs_data_err1::R)."]
pub type RD_RS_DATA_ERR1 = crate::Reg<rd_rs_data_err1::RD_RS_DATA_ERR1_SPEC>;
#[doc = "Represents rd_rs_data_err"]
pub mod rd_rs_data_err1;
#[doc = "eFuse clcok configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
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
#[doc = "eFuse raw interrupt register.\n\nRead-only, reset value `0`. Fields: [`R`](int_raw::R)."]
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
#[doc = "Controls the eFuse programming voltage.\n\nRead-write, reset value `0x0001_fe17`. Fields: [`R`](dac_conf::R), [`W`](dac_conf::W)."]
pub type DAC_CONF = crate::Reg<dac_conf::DAC_CONF_SPEC>;
#[doc = "Controls the eFuse programming voltage."]
pub mod dac_conf;
#[doc = "Configures read timing parameters.\n\nRead-write, reset value `0x0f01_0201`. Fields: [`R`](rd_tim_conf::R), [`W`](rd_tim_conf::W)."]
pub type RD_TIM_CONF = crate::Reg<rd_tim_conf::RD_TIM_CONF_SPEC>;
#[doc = "Configures read timing parameters."]
pub mod rd_tim_conf;
#[doc = "Configurarion register 1 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0126_6701`. Fields: [`R`](wr_tim_conf1::R), [`W`](wr_tim_conf1::W)."]
pub type WR_TIM_CONF1 = crate::Reg<wr_tim_conf1::WR_TIM_CONF1_SPEC>;
#[doc = "Configurarion register 1 of eFuse programming timing parameters."]
pub mod wr_tim_conf1;
#[doc = "Configurarion register 2 of eFuse programming timing parameters.\n\nRead-write, reset value `0x00a0_0140`. Fields: [`R`](wr_tim_conf2::R), [`W`](wr_tim_conf2::W)."]
pub type WR_TIM_CONF2 = crate::Reg<wr_tim_conf2::WR_TIM_CONF2_SPEC>;
#[doc = "Configurarion register 2 of eFuse programming timing parameters."]
pub mod wr_tim_conf2;
#[doc = "Configurarion register0 of eFuse programming time parameters and rs bypass operation.\n\nRead-write, reset value `0x2000`. Fields: [`R`](wr_tim_conf0_rs_bypass::R), [`W`](wr_tim_conf0_rs_bypass::W)."]
pub type WR_TIM_CONF0_RS_BYPASS = crate::Reg<wr_tim_conf0_rs_bypass::WR_TIM_CONF0_RS_BYPASS_SPEC>;
#[doc = "Configurarion register0 of eFuse programming time parameters and rs bypass operation."]
pub mod wr_tim_conf0_rs_bypass;
#[doc = "eFuse version register.\n\nRead-write, reset value `0x0250_2190`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "eFuse version register."]
pub mod date;
#[doc = "eFuse apb2otp block0 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_wr_dis::R)."]
pub type APB2OTP_WR_DIS = crate::Reg<apb2otp_wr_dis::APB2OTP_WR_DIS_SPEC>;
#[doc = "eFuse apb2otp block0 data register1."]
pub mod apb2otp_wr_dis;
#[doc = "eFuse apb2otp block0 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup1_w1::R)."]
pub type APB2OTP_BLK0_BACKUP1_W1 =
    crate::Reg<apb2otp_blk0_backup1_w1::APB2OTP_BLK0_BACKUP1_W1_SPEC>;
#[doc = "eFuse apb2otp block0 data register2."]
pub mod apb2otp_blk0_backup1_w1;
#[doc = "eFuse apb2otp block0 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup1_w2::R)."]
pub type APB2OTP_BLK0_BACKUP1_W2 =
    crate::Reg<apb2otp_blk0_backup1_w2::APB2OTP_BLK0_BACKUP1_W2_SPEC>;
#[doc = "eFuse apb2otp block0 data register3."]
pub mod apb2otp_blk0_backup1_w2;
#[doc = "eFuse apb2otp block0 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup1_w3::R)."]
pub type APB2OTP_BLK0_BACKUP1_W3 =
    crate::Reg<apb2otp_blk0_backup1_w3::APB2OTP_BLK0_BACKUP1_W3_SPEC>;
#[doc = "eFuse apb2otp block0 data register4."]
pub mod apb2otp_blk0_backup1_w3;
#[doc = "eFuse apb2otp block0 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup1_w4::R)."]
pub type APB2OTP_BLK0_BACKUP1_W4 =
    crate::Reg<apb2otp_blk0_backup1_w4::APB2OTP_BLK0_BACKUP1_W4_SPEC>;
#[doc = "eFuse apb2otp block0 data register5."]
pub mod apb2otp_blk0_backup1_w4;
#[doc = "eFuse apb2otp block0 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup1_w5::R)."]
pub type APB2OTP_BLK0_BACKUP1_W5 =
    crate::Reg<apb2otp_blk0_backup1_w5::APB2OTP_BLK0_BACKUP1_W5_SPEC>;
#[doc = "eFuse apb2otp block0 data register6."]
pub mod apb2otp_blk0_backup1_w5;
#[doc = "eFuse apb2otp block0 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup2_w1::R)."]
pub type APB2OTP_BLK0_BACKUP2_W1 =
    crate::Reg<apb2otp_blk0_backup2_w1::APB2OTP_BLK0_BACKUP2_W1_SPEC>;
#[doc = "eFuse apb2otp block0 data register7."]
pub mod apb2otp_blk0_backup2_w1;
#[doc = "eFuse apb2otp block0 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup2_w2::R)."]
pub type APB2OTP_BLK0_BACKUP2_W2 =
    crate::Reg<apb2otp_blk0_backup2_w2::APB2OTP_BLK0_BACKUP2_W2_SPEC>;
#[doc = "eFuse apb2otp block0 data register8."]
pub mod apb2otp_blk0_backup2_w2;
#[doc = "eFuse apb2otp block0 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup2_w3::R)."]
pub type APB2OTP_BLK0_BACKUP2_W3 =
    crate::Reg<apb2otp_blk0_backup2_w3::APB2OTP_BLK0_BACKUP2_W3_SPEC>;
#[doc = "eFuse apb2otp block0 data register9."]
pub mod apb2otp_blk0_backup2_w3;
#[doc = "eFuse apb2otp block0 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup2_w4::R)."]
pub type APB2OTP_BLK0_BACKUP2_W4 =
    crate::Reg<apb2otp_blk0_backup2_w4::APB2OTP_BLK0_BACKUP2_W4_SPEC>;
#[doc = "eFuse apb2otp block0 data register10."]
pub mod apb2otp_blk0_backup2_w4;
#[doc = "eFuse apb2otp block0 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup2_w5::R)."]
pub type APB2OTP_BLK0_BACKUP2_W5 =
    crate::Reg<apb2otp_blk0_backup2_w5::APB2OTP_BLK0_BACKUP2_W5_SPEC>;
#[doc = "eFuse apb2otp block0 data register11."]
pub mod apb2otp_blk0_backup2_w5;
#[doc = "eFuse apb2otp block0 data register12.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup3_w1::R)."]
pub type APB2OTP_BLK0_BACKUP3_W1 =
    crate::Reg<apb2otp_blk0_backup3_w1::APB2OTP_BLK0_BACKUP3_W1_SPEC>;
#[doc = "eFuse apb2otp block0 data register12."]
pub mod apb2otp_blk0_backup3_w1;
#[doc = "eFuse apb2otp block0 data register13.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup3_w2::R)."]
pub type APB2OTP_BLK0_BACKUP3_W2 =
    crate::Reg<apb2otp_blk0_backup3_w2::APB2OTP_BLK0_BACKUP3_W2_SPEC>;
#[doc = "eFuse apb2otp block0 data register13."]
pub mod apb2otp_blk0_backup3_w2;
#[doc = "eFuse apb2otp block0 data register14.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup3_w3::R)."]
pub type APB2OTP_BLK0_BACKUP3_W3 =
    crate::Reg<apb2otp_blk0_backup3_w3::APB2OTP_BLK0_BACKUP3_W3_SPEC>;
#[doc = "eFuse apb2otp block0 data register14."]
pub mod apb2otp_blk0_backup3_w3;
#[doc = "eFuse apb2otp block0 data register15.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup3_w4::R)."]
pub type APB2OTP_BLK0_BACKUP3_W4 =
    crate::Reg<apb2otp_blk0_backup3_w4::APB2OTP_BLK0_BACKUP3_W4_SPEC>;
#[doc = "eFuse apb2otp block0 data register15."]
pub mod apb2otp_blk0_backup3_w4;
#[doc = "eFuse apb2otp block0 data register16.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup3_w5::R)."]
pub type APB2OTP_BLK0_BACKUP3_W5 =
    crate::Reg<apb2otp_blk0_backup3_w5::APB2OTP_BLK0_BACKUP3_W5_SPEC>;
#[doc = "eFuse apb2otp block0 data register16."]
pub mod apb2otp_blk0_backup3_w5;
#[doc = "eFuse apb2otp block0 data register17.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup4_w1::R)."]
pub type APB2OTP_BLK0_BACKUP4_W1 =
    crate::Reg<apb2otp_blk0_backup4_w1::APB2OTP_BLK0_BACKUP4_W1_SPEC>;
#[doc = "eFuse apb2otp block0 data register17."]
pub mod apb2otp_blk0_backup4_w1;
#[doc = "eFuse apb2otp block0 data register18.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup4_w2::R)."]
pub type APB2OTP_BLK0_BACKUP4_W2 =
    crate::Reg<apb2otp_blk0_backup4_w2::APB2OTP_BLK0_BACKUP4_W2_SPEC>;
#[doc = "eFuse apb2otp block0 data register18."]
pub mod apb2otp_blk0_backup4_w2;
#[doc = "eFuse apb2otp block0 data register19.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup4_w3::R)."]
pub type APB2OTP_BLK0_BACKUP4_W3 =
    crate::Reg<apb2otp_blk0_backup4_w3::APB2OTP_BLK0_BACKUP4_W3_SPEC>;
#[doc = "eFuse apb2otp block0 data register19."]
pub mod apb2otp_blk0_backup4_w3;
#[doc = "eFuse apb2otp block0 data register20.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup4_w4::R)."]
pub type APB2OTP_BLK0_BACKUP4_W4 =
    crate::Reg<apb2otp_blk0_backup4_w4::APB2OTP_BLK0_BACKUP4_W4_SPEC>;
#[doc = "eFuse apb2otp block0 data register20."]
pub mod apb2otp_blk0_backup4_w4;
#[doc = "eFuse apb2otp block0 data register21.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk0_backup4_w5::R)."]
pub type APB2OTP_BLK0_BACKUP4_W5 =
    crate::Reg<apb2otp_blk0_backup4_w5::APB2OTP_BLK0_BACKUP4_W5_SPEC>;
#[doc = "eFuse apb2otp block0 data register21."]
pub mod apb2otp_blk0_backup4_w5;
#[doc = "eFuse apb2otp block1 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w1::R)."]
pub type APB2OTP_BLK1_W1 = crate::Reg<apb2otp_blk1_w1::APB2OTP_BLK1_W1_SPEC>;
#[doc = "eFuse apb2otp block1 data register1."]
pub mod apb2otp_blk1_w1;
#[doc = "eFuse apb2otp block1 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w2::R)."]
pub type APB2OTP_BLK1_W2 = crate::Reg<apb2otp_blk1_w2::APB2OTP_BLK1_W2_SPEC>;
#[doc = "eFuse apb2otp block1 data register2."]
pub mod apb2otp_blk1_w2;
#[doc = "eFuse apb2otp block1 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w3::R)."]
pub type APB2OTP_BLK1_W3 = crate::Reg<apb2otp_blk1_w3::APB2OTP_BLK1_W3_SPEC>;
#[doc = "eFuse apb2otp block1 data register3."]
pub mod apb2otp_blk1_w3;
#[doc = "eFuse apb2otp block1 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w4::R)."]
pub type APB2OTP_BLK1_W4 = crate::Reg<apb2otp_blk1_w4::APB2OTP_BLK1_W4_SPEC>;
#[doc = "eFuse apb2otp block1 data register4."]
pub mod apb2otp_blk1_w4;
#[doc = "eFuse apb2otp block1 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w5::R)."]
pub type APB2OTP_BLK1_W5 = crate::Reg<apb2otp_blk1_w5::APB2OTP_BLK1_W5_SPEC>;
#[doc = "eFuse apb2otp block1 data register5."]
pub mod apb2otp_blk1_w5;
#[doc = "eFuse apb2otp block1 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w6::R)."]
pub type APB2OTP_BLK1_W6 = crate::Reg<apb2otp_blk1_w6::APB2OTP_BLK1_W6_SPEC>;
#[doc = "eFuse apb2otp block1 data register6."]
pub mod apb2otp_blk1_w6;
#[doc = "eFuse apb2otp block1 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w7::R)."]
pub type APB2OTP_BLK1_W7 = crate::Reg<apb2otp_blk1_w7::APB2OTP_BLK1_W7_SPEC>;
#[doc = "eFuse apb2otp block1 data register7."]
pub mod apb2otp_blk1_w7;
#[doc = "eFuse apb2otp block1 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w8::R)."]
pub type APB2OTP_BLK1_W8 = crate::Reg<apb2otp_blk1_w8::APB2OTP_BLK1_W8_SPEC>;
#[doc = "eFuse apb2otp block1 data register8."]
pub mod apb2otp_blk1_w8;
#[doc = "eFuse apb2otp block1 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk1_w9::R)."]
pub type APB2OTP_BLK1_W9 = crate::Reg<apb2otp_blk1_w9::APB2OTP_BLK1_W9_SPEC>;
#[doc = "eFuse apb2otp block1 data register9."]
pub mod apb2otp_blk1_w9;
#[doc = "eFuse apb2otp block2 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w1::R)."]
pub type APB2OTP_BLK2_W1 = crate::Reg<apb2otp_blk2_w1::APB2OTP_BLK2_W1_SPEC>;
#[doc = "eFuse apb2otp block2 data register1."]
pub mod apb2otp_blk2_w1;
#[doc = "eFuse apb2otp block2 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w2::R)."]
pub type APB2OTP_BLK2_W2 = crate::Reg<apb2otp_blk2_w2::APB2OTP_BLK2_W2_SPEC>;
#[doc = "eFuse apb2otp block2 data register2."]
pub mod apb2otp_blk2_w2;
#[doc = "eFuse apb2otp block2 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w3::R)."]
pub type APB2OTP_BLK2_W3 = crate::Reg<apb2otp_blk2_w3::APB2OTP_BLK2_W3_SPEC>;
#[doc = "eFuse apb2otp block2 data register3."]
pub mod apb2otp_blk2_w3;
#[doc = "eFuse apb2otp block2 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w4::R)."]
pub type APB2OTP_BLK2_W4 = crate::Reg<apb2otp_blk2_w4::APB2OTP_BLK2_W4_SPEC>;
#[doc = "eFuse apb2otp block2 data register4."]
pub mod apb2otp_blk2_w4;
#[doc = "eFuse apb2otp block2 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w5::R)."]
pub type APB2OTP_BLK2_W5 = crate::Reg<apb2otp_blk2_w5::APB2OTP_BLK2_W5_SPEC>;
#[doc = "eFuse apb2otp block2 data register5."]
pub mod apb2otp_blk2_w5;
#[doc = "eFuse apb2otp block2 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w6::R)."]
pub type APB2OTP_BLK2_W6 = crate::Reg<apb2otp_blk2_w6::APB2OTP_BLK2_W6_SPEC>;
#[doc = "eFuse apb2otp block2 data register6."]
pub mod apb2otp_blk2_w6;
#[doc = "eFuse apb2otp block2 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w7::R)."]
pub type APB2OTP_BLK2_W7 = crate::Reg<apb2otp_blk2_w7::APB2OTP_BLK2_W7_SPEC>;
#[doc = "eFuse apb2otp block2 data register7."]
pub mod apb2otp_blk2_w7;
#[doc = "eFuse apb2otp block2 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w8::R)."]
pub type APB2OTP_BLK2_W8 = crate::Reg<apb2otp_blk2_w8::APB2OTP_BLK2_W8_SPEC>;
#[doc = "eFuse apb2otp block2 data register8."]
pub mod apb2otp_blk2_w8;
#[doc = "eFuse apb2otp block2 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w9::R)."]
pub type APB2OTP_BLK2_W9 = crate::Reg<apb2otp_blk2_w9::APB2OTP_BLK2_W9_SPEC>;
#[doc = "eFuse apb2otp block2 data register9."]
pub mod apb2otp_blk2_w9;
#[doc = "eFuse apb2otp block2 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w10::R)."]
pub type APB2OTP_BLK2_W10 = crate::Reg<apb2otp_blk2_w10::APB2OTP_BLK2_W10_SPEC>;
#[doc = "eFuse apb2otp block2 data register10."]
pub mod apb2otp_blk2_w10;
#[doc = "eFuse apb2otp block2 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk2_w11::R)."]
pub type APB2OTP_BLK2_W11 = crate::Reg<apb2otp_blk2_w11::APB2OTP_BLK2_W11_SPEC>;
#[doc = "eFuse apb2otp block2 data register11."]
pub mod apb2otp_blk2_w11;
#[doc = "eFuse apb2otp block3 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w1::R)."]
pub type APB2OTP_BLK3_W1 = crate::Reg<apb2otp_blk3_w1::APB2OTP_BLK3_W1_SPEC>;
#[doc = "eFuse apb2otp block3 data register1."]
pub mod apb2otp_blk3_w1;
#[doc = "eFuse apb2otp block3 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w2::R)."]
pub type APB2OTP_BLK3_W2 = crate::Reg<apb2otp_blk3_w2::APB2OTP_BLK3_W2_SPEC>;
#[doc = "eFuse apb2otp block3 data register2."]
pub mod apb2otp_blk3_w2;
#[doc = "eFuse apb2otp block3 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w3::R)."]
pub type APB2OTP_BLK3_W3 = crate::Reg<apb2otp_blk3_w3::APB2OTP_BLK3_W3_SPEC>;
#[doc = "eFuse apb2otp block3 data register3."]
pub mod apb2otp_blk3_w3;
#[doc = "eFuse apb2otp block3 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w4::R)."]
pub type APB2OTP_BLK3_W4 = crate::Reg<apb2otp_blk3_w4::APB2OTP_BLK3_W4_SPEC>;
#[doc = "eFuse apb2otp block3 data register4."]
pub mod apb2otp_blk3_w4;
#[doc = "eFuse apb2otp block3 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w5::R)."]
pub type APB2OTP_BLK3_W5 = crate::Reg<apb2otp_blk3_w5::APB2OTP_BLK3_W5_SPEC>;
#[doc = "eFuse apb2otp block3 data register5."]
pub mod apb2otp_blk3_w5;
#[doc = "eFuse apb2otp block3 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w6::R)."]
pub type APB2OTP_BLK3_W6 = crate::Reg<apb2otp_blk3_w6::APB2OTP_BLK3_W6_SPEC>;
#[doc = "eFuse apb2otp block3 data register6."]
pub mod apb2otp_blk3_w6;
#[doc = "eFuse apb2otp block3 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w7::R)."]
pub type APB2OTP_BLK3_W7 = crate::Reg<apb2otp_blk3_w7::APB2OTP_BLK3_W7_SPEC>;
#[doc = "eFuse apb2otp block3 data register7."]
pub mod apb2otp_blk3_w7;
#[doc = "eFuse apb2otp block3 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w8::R)."]
pub type APB2OTP_BLK3_W8 = crate::Reg<apb2otp_blk3_w8::APB2OTP_BLK3_W8_SPEC>;
#[doc = "eFuse apb2otp block3 data register8."]
pub mod apb2otp_blk3_w8;
#[doc = "eFuse apb2otp block3 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w9::R)."]
pub type APB2OTP_BLK3_W9 = crate::Reg<apb2otp_blk3_w9::APB2OTP_BLK3_W9_SPEC>;
#[doc = "eFuse apb2otp block3 data register9."]
pub mod apb2otp_blk3_w9;
#[doc = "eFuse apb2otp block3 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w10::R)."]
pub type APB2OTP_BLK3_W10 = crate::Reg<apb2otp_blk3_w10::APB2OTP_BLK3_W10_SPEC>;
#[doc = "eFuse apb2otp block3 data register10."]
pub mod apb2otp_blk3_w10;
#[doc = "eFuse apb2otp block3 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk3_w11::R)."]
pub type APB2OTP_BLK3_W11 = crate::Reg<apb2otp_blk3_w11::APB2OTP_BLK3_W11_SPEC>;
#[doc = "eFuse apb2otp block3 data register11."]
pub mod apb2otp_blk3_w11;
#[doc = "eFuse apb2otp block4 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w1::R)."]
pub type APB2OTP_BLK4_W1 = crate::Reg<apb2otp_blk4_w1::APB2OTP_BLK4_W1_SPEC>;
#[doc = "eFuse apb2otp block4 data register1."]
pub mod apb2otp_blk4_w1;
#[doc = "eFuse apb2otp block4 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w2::R)."]
pub type APB2OTP_BLK4_W2 = crate::Reg<apb2otp_blk4_w2::APB2OTP_BLK4_W2_SPEC>;
#[doc = "eFuse apb2otp block4 data register2."]
pub mod apb2otp_blk4_w2;
#[doc = "eFuse apb2otp block4 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w3::R)."]
pub type APB2OTP_BLK4_W3 = crate::Reg<apb2otp_blk4_w3::APB2OTP_BLK4_W3_SPEC>;
#[doc = "eFuse apb2otp block4 data register3."]
pub mod apb2otp_blk4_w3;
#[doc = "eFuse apb2otp block4 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w4::R)."]
pub type APB2OTP_BLK4_W4 = crate::Reg<apb2otp_blk4_w4::APB2OTP_BLK4_W4_SPEC>;
#[doc = "eFuse apb2otp block4 data register4."]
pub mod apb2otp_blk4_w4;
#[doc = "eFuse apb2otp block4 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w5::R)."]
pub type APB2OTP_BLK4_W5 = crate::Reg<apb2otp_blk4_w5::APB2OTP_BLK4_W5_SPEC>;
#[doc = "eFuse apb2otp block4 data register5."]
pub mod apb2otp_blk4_w5;
#[doc = "eFuse apb2otp block4 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w6::R)."]
pub type APB2OTP_BLK4_W6 = crate::Reg<apb2otp_blk4_w6::APB2OTP_BLK4_W6_SPEC>;
#[doc = "eFuse apb2otp block4 data register6."]
pub mod apb2otp_blk4_w6;
#[doc = "eFuse apb2otp block4 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w7::R)."]
pub type APB2OTP_BLK4_W7 = crate::Reg<apb2otp_blk4_w7::APB2OTP_BLK4_W7_SPEC>;
#[doc = "eFuse apb2otp block4 data register7."]
pub mod apb2otp_blk4_w7;
#[doc = "eFuse apb2otp block4 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w8::R)."]
pub type APB2OTP_BLK4_W8 = crate::Reg<apb2otp_blk4_w8::APB2OTP_BLK4_W8_SPEC>;
#[doc = "eFuse apb2otp block4 data register8."]
pub mod apb2otp_blk4_w8;
#[doc = "eFuse apb2otp block4 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w9::R)."]
pub type APB2OTP_BLK4_W9 = crate::Reg<apb2otp_blk4_w9::APB2OTP_BLK4_W9_SPEC>;
#[doc = "eFuse apb2otp block4 data register9."]
pub mod apb2otp_blk4_w9;
#[doc = "eFuse apb2otp block4 data registe10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w10::R)."]
pub type APB2OTP_BLK4_W10 = crate::Reg<apb2otp_blk4_w10::APB2OTP_BLK4_W10_SPEC>;
#[doc = "eFuse apb2otp block4 data registe10."]
pub mod apb2otp_blk4_w10;
#[doc = "eFuse apb2otp block4 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk4_w11::R)."]
pub type APB2OTP_BLK4_W11 = crate::Reg<apb2otp_blk4_w11::APB2OTP_BLK4_W11_SPEC>;
#[doc = "eFuse apb2otp block4 data register11."]
pub mod apb2otp_blk4_w11;
#[doc = "eFuse apb2otp block5 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w1::R)."]
pub type APB2OTP_BLK5_W1 = crate::Reg<apb2otp_blk5_w1::APB2OTP_BLK5_W1_SPEC>;
#[doc = "eFuse apb2otp block5 data register1."]
pub mod apb2otp_blk5_w1;
#[doc = "eFuse apb2otp block5 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w2::R)."]
pub type APB2OTP_BLK5_W2 = crate::Reg<apb2otp_blk5_w2::APB2OTP_BLK5_W2_SPEC>;
#[doc = "eFuse apb2otp block5 data register2."]
pub mod apb2otp_blk5_w2;
#[doc = "eFuse apb2otp block5 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w3::R)."]
pub type APB2OTP_BLK5_W3 = crate::Reg<apb2otp_blk5_w3::APB2OTP_BLK5_W3_SPEC>;
#[doc = "eFuse apb2otp block5 data register3."]
pub mod apb2otp_blk5_w3;
#[doc = "eFuse apb2otp block5 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w4::R)."]
pub type APB2OTP_BLK5_W4 = crate::Reg<apb2otp_blk5_w4::APB2OTP_BLK5_W4_SPEC>;
#[doc = "eFuse apb2otp block5 data register4."]
pub mod apb2otp_blk5_w4;
#[doc = "eFuse apb2otp block5 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w5::R)."]
pub type APB2OTP_BLK5_W5 = crate::Reg<apb2otp_blk5_w5::APB2OTP_BLK5_W5_SPEC>;
#[doc = "eFuse apb2otp block5 data register5."]
pub mod apb2otp_blk5_w5;
#[doc = "eFuse apb2otp block5 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w6::R)."]
pub type APB2OTP_BLK5_W6 = crate::Reg<apb2otp_blk5_w6::APB2OTP_BLK5_W6_SPEC>;
#[doc = "eFuse apb2otp block5 data register6."]
pub mod apb2otp_blk5_w6;
#[doc = "eFuse apb2otp block5 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w7::R)."]
pub type APB2OTP_BLK5_W7 = crate::Reg<apb2otp_blk5_w7::APB2OTP_BLK5_W7_SPEC>;
#[doc = "eFuse apb2otp block5 data register7."]
pub mod apb2otp_blk5_w7;
#[doc = "eFuse apb2otp block5 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w8::R)."]
pub type APB2OTP_BLK5_W8 = crate::Reg<apb2otp_blk5_w8::APB2OTP_BLK5_W8_SPEC>;
#[doc = "eFuse apb2otp block5 data register8."]
pub mod apb2otp_blk5_w8;
#[doc = "eFuse apb2otp block5 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w9::R)."]
pub type APB2OTP_BLK5_W9 = crate::Reg<apb2otp_blk5_w9::APB2OTP_BLK5_W9_SPEC>;
#[doc = "eFuse apb2otp block5 data register9."]
pub mod apb2otp_blk5_w9;
#[doc = "eFuse apb2otp block5 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w10::R)."]
pub type APB2OTP_BLK5_W10 = crate::Reg<apb2otp_blk5_w10::APB2OTP_BLK5_W10_SPEC>;
#[doc = "eFuse apb2otp block5 data register10."]
pub mod apb2otp_blk5_w10;
#[doc = "eFuse apb2otp block5 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk5_w11::R)."]
pub type APB2OTP_BLK5_W11 = crate::Reg<apb2otp_blk5_w11::APB2OTP_BLK5_W11_SPEC>;
#[doc = "eFuse apb2otp block5 data register11."]
pub mod apb2otp_blk5_w11;
#[doc = "eFuse apb2otp block6 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w1::R)."]
pub type APB2OTP_BLK6_W1 = crate::Reg<apb2otp_blk6_w1::APB2OTP_BLK6_W1_SPEC>;
#[doc = "eFuse apb2otp block6 data register1."]
pub mod apb2otp_blk6_w1;
#[doc = "eFuse apb2otp block6 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w2::R)."]
pub type APB2OTP_BLK6_W2 = crate::Reg<apb2otp_blk6_w2::APB2OTP_BLK6_W2_SPEC>;
#[doc = "eFuse apb2otp block6 data register2."]
pub mod apb2otp_blk6_w2;
#[doc = "eFuse apb2otp block6 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w3::R)."]
pub type APB2OTP_BLK6_W3 = crate::Reg<apb2otp_blk6_w3::APB2OTP_BLK6_W3_SPEC>;
#[doc = "eFuse apb2otp block6 data register3."]
pub mod apb2otp_blk6_w3;
#[doc = "eFuse apb2otp block6 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w4::R)."]
pub type APB2OTP_BLK6_W4 = crate::Reg<apb2otp_blk6_w4::APB2OTP_BLK6_W4_SPEC>;
#[doc = "eFuse apb2otp block6 data register4."]
pub mod apb2otp_blk6_w4;
#[doc = "eFuse apb2otp block6 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w5::R)."]
pub type APB2OTP_BLK6_W5 = crate::Reg<apb2otp_blk6_w5::APB2OTP_BLK6_W5_SPEC>;
#[doc = "eFuse apb2otp block6 data register5."]
pub mod apb2otp_blk6_w5;
#[doc = "eFuse apb2otp block6 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w6::R)."]
pub type APB2OTP_BLK6_W6 = crate::Reg<apb2otp_blk6_w6::APB2OTP_BLK6_W6_SPEC>;
#[doc = "eFuse apb2otp block6 data register6."]
pub mod apb2otp_blk6_w6;
#[doc = "eFuse apb2otp block6 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w7::R)."]
pub type APB2OTP_BLK6_W7 = crate::Reg<apb2otp_blk6_w7::APB2OTP_BLK6_W7_SPEC>;
#[doc = "eFuse apb2otp block6 data register7."]
pub mod apb2otp_blk6_w7;
#[doc = "eFuse apb2otp block6 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w8::R)."]
pub type APB2OTP_BLK6_W8 = crate::Reg<apb2otp_blk6_w8::APB2OTP_BLK6_W8_SPEC>;
#[doc = "eFuse apb2otp block6 data register8."]
pub mod apb2otp_blk6_w8;
#[doc = "eFuse apb2otp block6 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w9::R)."]
pub type APB2OTP_BLK6_W9 = crate::Reg<apb2otp_blk6_w9::APB2OTP_BLK6_W9_SPEC>;
#[doc = "eFuse apb2otp block6 data register9."]
pub mod apb2otp_blk6_w9;
#[doc = "eFuse apb2otp block6 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w10::R)."]
pub type APB2OTP_BLK6_W10 = crate::Reg<apb2otp_blk6_w10::APB2OTP_BLK6_W10_SPEC>;
#[doc = "eFuse apb2otp block6 data register10."]
pub mod apb2otp_blk6_w10;
#[doc = "eFuse apb2otp block6 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk6_w11::R)."]
pub type APB2OTP_BLK6_W11 = crate::Reg<apb2otp_blk6_w11::APB2OTP_BLK6_W11_SPEC>;
#[doc = "eFuse apb2otp block6 data register11."]
pub mod apb2otp_blk6_w11;
#[doc = "eFuse apb2otp block7 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w1::R)."]
pub type APB2OTP_BLK7_W1 = crate::Reg<apb2otp_blk7_w1::APB2OTP_BLK7_W1_SPEC>;
#[doc = "eFuse apb2otp block7 data register1."]
pub mod apb2otp_blk7_w1;
#[doc = "eFuse apb2otp block7 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w2::R)."]
pub type APB2OTP_BLK7_W2 = crate::Reg<apb2otp_blk7_w2::APB2OTP_BLK7_W2_SPEC>;
#[doc = "eFuse apb2otp block7 data register2."]
pub mod apb2otp_blk7_w2;
#[doc = "eFuse apb2otp block7 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w3::R)."]
pub type APB2OTP_BLK7_W3 = crate::Reg<apb2otp_blk7_w3::APB2OTP_BLK7_W3_SPEC>;
#[doc = "eFuse apb2otp block7 data register3."]
pub mod apb2otp_blk7_w3;
#[doc = "eFuse apb2otp block7 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w4::R)."]
pub type APB2OTP_BLK7_W4 = crate::Reg<apb2otp_blk7_w4::APB2OTP_BLK7_W4_SPEC>;
#[doc = "eFuse apb2otp block7 data register4."]
pub mod apb2otp_blk7_w4;
#[doc = "eFuse apb2otp block7 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w5::R)."]
pub type APB2OTP_BLK7_W5 = crate::Reg<apb2otp_blk7_w5::APB2OTP_BLK7_W5_SPEC>;
#[doc = "eFuse apb2otp block7 data register5."]
pub mod apb2otp_blk7_w5;
#[doc = "eFuse apb2otp block7 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w6::R)."]
pub type APB2OTP_BLK7_W6 = crate::Reg<apb2otp_blk7_w6::APB2OTP_BLK7_W6_SPEC>;
#[doc = "eFuse apb2otp block7 data register6."]
pub mod apb2otp_blk7_w6;
#[doc = "eFuse apb2otp block7 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w7::R)."]
pub type APB2OTP_BLK7_W7 = crate::Reg<apb2otp_blk7_w7::APB2OTP_BLK7_W7_SPEC>;
#[doc = "eFuse apb2otp block7 data register7."]
pub mod apb2otp_blk7_w7;
#[doc = "eFuse apb2otp block7 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w8::R)."]
pub type APB2OTP_BLK7_W8 = crate::Reg<apb2otp_blk7_w8::APB2OTP_BLK7_W8_SPEC>;
#[doc = "eFuse apb2otp block7 data register8."]
pub mod apb2otp_blk7_w8;
#[doc = "eFuse apb2otp block7 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w9::R)."]
pub type APB2OTP_BLK7_W9 = crate::Reg<apb2otp_blk7_w9::APB2OTP_BLK7_W9_SPEC>;
#[doc = "eFuse apb2otp block7 data register9."]
pub mod apb2otp_blk7_w9;
#[doc = "eFuse apb2otp block7 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w10::R)."]
pub type APB2OTP_BLK7_W10 = crate::Reg<apb2otp_blk7_w10::APB2OTP_BLK7_W10_SPEC>;
#[doc = "eFuse apb2otp block7 data register10."]
pub mod apb2otp_blk7_w10;
#[doc = "eFuse apb2otp block7 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk7_w11::R)."]
pub type APB2OTP_BLK7_W11 = crate::Reg<apb2otp_blk7_w11::APB2OTP_BLK7_W11_SPEC>;
#[doc = "eFuse apb2otp block7 data register11."]
pub mod apb2otp_blk7_w11;
#[doc = "eFuse apb2otp block8 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w1::R)."]
pub type APB2OTP_BLK8_W1 = crate::Reg<apb2otp_blk8_w1::APB2OTP_BLK8_W1_SPEC>;
#[doc = "eFuse apb2otp block8 data register1."]
pub mod apb2otp_blk8_w1;
#[doc = "eFuse apb2otp block8 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w2::R)."]
pub type APB2OTP_BLK8_W2 = crate::Reg<apb2otp_blk8_w2::APB2OTP_BLK8_W2_SPEC>;
#[doc = "eFuse apb2otp block8 data register2."]
pub mod apb2otp_blk8_w2;
#[doc = "eFuse apb2otp block8 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w3::R)."]
pub type APB2OTP_BLK8_W3 = crate::Reg<apb2otp_blk8_w3::APB2OTP_BLK8_W3_SPEC>;
#[doc = "eFuse apb2otp block8 data register3."]
pub mod apb2otp_blk8_w3;
#[doc = "eFuse apb2otp block8 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w4::R)."]
pub type APB2OTP_BLK8_W4 = crate::Reg<apb2otp_blk8_w4::APB2OTP_BLK8_W4_SPEC>;
#[doc = "eFuse apb2otp block8 data register4."]
pub mod apb2otp_blk8_w4;
#[doc = "eFuse apb2otp block8 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w5::R)."]
pub type APB2OTP_BLK8_W5 = crate::Reg<apb2otp_blk8_w5::APB2OTP_BLK8_W5_SPEC>;
#[doc = "eFuse apb2otp block8 data register5."]
pub mod apb2otp_blk8_w5;
#[doc = "eFuse apb2otp block8 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w6::R)."]
pub type APB2OTP_BLK8_W6 = crate::Reg<apb2otp_blk8_w6::APB2OTP_BLK8_W6_SPEC>;
#[doc = "eFuse apb2otp block8 data register6."]
pub mod apb2otp_blk8_w6;
#[doc = "eFuse apb2otp block8 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w7::R)."]
pub type APB2OTP_BLK8_W7 = crate::Reg<apb2otp_blk8_w7::APB2OTP_BLK8_W7_SPEC>;
#[doc = "eFuse apb2otp block8 data register7."]
pub mod apb2otp_blk8_w7;
#[doc = "eFuse apb2otp block8 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w8::R)."]
pub type APB2OTP_BLK8_W8 = crate::Reg<apb2otp_blk8_w8::APB2OTP_BLK8_W8_SPEC>;
#[doc = "eFuse apb2otp block8 data register8."]
pub mod apb2otp_blk8_w8;
#[doc = "eFuse apb2otp block8 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w9::R)."]
pub type APB2OTP_BLK8_W9 = crate::Reg<apb2otp_blk8_w9::APB2OTP_BLK8_W9_SPEC>;
#[doc = "eFuse apb2otp block8 data register9."]
pub mod apb2otp_blk8_w9;
#[doc = "eFuse apb2otp block8 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w10::R)."]
pub type APB2OTP_BLK8_W10 = crate::Reg<apb2otp_blk8_w10::APB2OTP_BLK8_W10_SPEC>;
#[doc = "eFuse apb2otp block8 data register10."]
pub mod apb2otp_blk8_w10;
#[doc = "eFuse apb2otp block8 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk8_w11::R)."]
pub type APB2OTP_BLK8_W11 = crate::Reg<apb2otp_blk8_w11::APB2OTP_BLK8_W11_SPEC>;
#[doc = "eFuse apb2otp block8 data register11."]
pub mod apb2otp_blk8_w11;
#[doc = "eFuse apb2otp block9 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w1::R)."]
pub type APB2OTP_BLK9_W1 = crate::Reg<apb2otp_blk9_w1::APB2OTP_BLK9_W1_SPEC>;
#[doc = "eFuse apb2otp block9 data register1."]
pub mod apb2otp_blk9_w1;
#[doc = "eFuse apb2otp block9 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w2::R)."]
pub type APB2OTP_BLK9_W2 = crate::Reg<apb2otp_blk9_w2::APB2OTP_BLK9_W2_SPEC>;
#[doc = "eFuse apb2otp block9 data register2."]
pub mod apb2otp_blk9_w2;
#[doc = "eFuse apb2otp block9 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w3::R)."]
pub type APB2OTP_BLK9_W3 = crate::Reg<apb2otp_blk9_w3::APB2OTP_BLK9_W3_SPEC>;
#[doc = "eFuse apb2otp block9 data register3."]
pub mod apb2otp_blk9_w3;
#[doc = "eFuse apb2otp block9 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w4::R)."]
pub type APB2OTP_BLK9_W4 = crate::Reg<apb2otp_blk9_w4::APB2OTP_BLK9_W4_SPEC>;
#[doc = "eFuse apb2otp block9 data register4."]
pub mod apb2otp_blk9_w4;
#[doc = "eFuse apb2otp block9 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w5::R)."]
pub type APB2OTP_BLK9_W5 = crate::Reg<apb2otp_blk9_w5::APB2OTP_BLK9_W5_SPEC>;
#[doc = "eFuse apb2otp block9 data register5."]
pub mod apb2otp_blk9_w5;
#[doc = "eFuse apb2otp block9 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w6::R)."]
pub type APB2OTP_BLK9_W6 = crate::Reg<apb2otp_blk9_w6::APB2OTP_BLK9_W6_SPEC>;
#[doc = "eFuse apb2otp block9 data register6."]
pub mod apb2otp_blk9_w6;
#[doc = "eFuse apb2otp block9 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w7::R)."]
pub type APB2OTP_BLK9_W7 = crate::Reg<apb2otp_blk9_w7::APB2OTP_BLK9_W7_SPEC>;
#[doc = "eFuse apb2otp block9 data register7."]
pub mod apb2otp_blk9_w7;
#[doc = "eFuse apb2otp block9 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w8::R)."]
pub type APB2OTP_BLK9_W8 = crate::Reg<apb2otp_blk9_w8::APB2OTP_BLK9_W8_SPEC>;
#[doc = "eFuse apb2otp block9 data register8."]
pub mod apb2otp_blk9_w8;
#[doc = "eFuse apb2otp block9 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w9::R)."]
pub type APB2OTP_BLK9_W9 = crate::Reg<apb2otp_blk9_w9::APB2OTP_BLK9_W9_SPEC>;
#[doc = "eFuse apb2otp block9 data register9."]
pub mod apb2otp_blk9_w9;
#[doc = "eFuse apb2otp block9 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w10::R)."]
pub type APB2OTP_BLK9_W10 = crate::Reg<apb2otp_blk9_w10::APB2OTP_BLK9_W10_SPEC>;
#[doc = "eFuse apb2otp block9 data register10."]
pub mod apb2otp_blk9_w10;
#[doc = "eFuse apb2otp block9 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk9_w11::R)."]
pub type APB2OTP_BLK9_W11 = crate::Reg<apb2otp_blk9_w11::APB2OTP_BLK9_W11_SPEC>;
#[doc = "eFuse apb2otp block9 data register11."]
pub mod apb2otp_blk9_w11;
#[doc = "eFuse apb2otp block10 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w1::R)."]
pub type APB2OTP_BLK10_W1 = crate::Reg<apb2otp_blk10_w1::APB2OTP_BLK10_W1_SPEC>;
#[doc = "eFuse apb2otp block10 data register1."]
pub mod apb2otp_blk10_w1;
#[doc = "eFuse apb2otp block10 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w2::R)."]
pub type APB2OTP_BLK10_W2 = crate::Reg<apb2otp_blk10_w2::APB2OTP_BLK10_W2_SPEC>;
#[doc = "eFuse apb2otp block10 data register2."]
pub mod apb2otp_blk10_w2;
#[doc = "eFuse apb2otp block10 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w3::R)."]
pub type APB2OTP_BLK10_W3 = crate::Reg<apb2otp_blk10_w3::APB2OTP_BLK10_W3_SPEC>;
#[doc = "eFuse apb2otp block10 data register3."]
pub mod apb2otp_blk10_w3;
#[doc = "eFuse apb2otp block10 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w4::R)."]
pub type APB2OTP_BLK10_W4 = crate::Reg<apb2otp_blk10_w4::APB2OTP_BLK10_W4_SPEC>;
#[doc = "eFuse apb2otp block10 data register4."]
pub mod apb2otp_blk10_w4;
#[doc = "eFuse apb2otp block10 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w5::R)."]
pub type APB2OTP_BLK10_W5 = crate::Reg<apb2otp_blk10_w5::APB2OTP_BLK10_W5_SPEC>;
#[doc = "eFuse apb2otp block10 data register5."]
pub mod apb2otp_blk10_w5;
#[doc = "eFuse apb2otp block10 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w6::R)."]
pub type APB2OTP_BLK10_W6 = crate::Reg<apb2otp_blk10_w6::APB2OTP_BLK10_W6_SPEC>;
#[doc = "eFuse apb2otp block10 data register6."]
pub mod apb2otp_blk10_w6;
#[doc = "eFuse apb2otp block10 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w7::R)."]
pub type APB2OTP_BLK10_W7 = crate::Reg<apb2otp_blk10_w7::APB2OTP_BLK10_W7_SPEC>;
#[doc = "eFuse apb2otp block10 data register7."]
pub mod apb2otp_blk10_w7;
#[doc = "eFuse apb2otp block10 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w8::R)."]
pub type APB2OTP_BLK10_W8 = crate::Reg<apb2otp_blk10_w8::APB2OTP_BLK10_W8_SPEC>;
#[doc = "eFuse apb2otp block10 data register8."]
pub mod apb2otp_blk10_w8;
#[doc = "eFuse apb2otp block10 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w9::R)."]
pub type APB2OTP_BLK10_W9 = crate::Reg<apb2otp_blk10_w9::APB2OTP_BLK10_W9_SPEC>;
#[doc = "eFuse apb2otp block10 data register9."]
pub mod apb2otp_blk10_w9;
#[doc = "eFuse apb2otp block10 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w10::R)."]
pub type APB2OTP_BLK10_W10 = crate::Reg<apb2otp_blk10_w10::APB2OTP_BLK10_W10_SPEC>;
#[doc = "eFuse apb2otp block10 data register10."]
pub mod apb2otp_blk10_w10;
#[doc = "eFuse apb2otp block10 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](apb2otp_blk10_w11::R)."]
pub type APB2OTP_BLK10_W11 = crate::Reg<apb2otp_blk10_w11::APB2OTP_BLK10_W11_SPEC>;
#[doc = "eFuse apb2otp block10 data register11."]
pub mod apb2otp_blk10_w11;
#[doc = "eFuse apb2otp enable configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](apb2otp_en::R), [`W`](apb2otp_en::W)."]
pub type APB2OTP_EN = crate::Reg<apb2otp_en::APB2OTP_EN_SPEC>;
#[doc = "eFuse apb2otp enable configuration register."]
pub mod apb2otp_en;
