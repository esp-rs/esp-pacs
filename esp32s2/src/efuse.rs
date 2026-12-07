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
    #[doc = "0x00..0x20 - Register %s that stores data to be programmed."]
    #[inline(always)]
    pub const fn pgm_data(self, n: usize) -> PGM_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <PGM_DATA>::from_ptr(self.ptr.wrapping_add(0 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x00..0x20 - Register %s that stores data to be programmed."]
    #[inline(always)]
    pub fn pgm_data_iter(self) -> crate::ArrayIter<PGM_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(0), 4, 8) }
    }
    #[doc = "0x20..0x2c - Register %s that stores the RS code to be programmed."]
    #[inline(always)]
    pub const fn pgm_check_value(self, n: usize) -> PGM_CHECK_VALUE {
        #[allow(clippy::no_effect)]
        [(); 3][n];
        unsafe { <PGM_CHECK_VALUE>::from_ptr(self.ptr.wrapping_add(32 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x20..0x2c - Register %s that stores the RS code to be programmed."]
    #[inline(always)]
    pub fn pgm_check_value_iter(self) -> crate::ArrayIter<PGM_CHECK_VALUE> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(32), 4, 3) }
    }
    #[doc = "0x2c - Register 0 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_wr_dis(self) -> RD_WR_DIS {
        unsafe { <RD_WR_DIS>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Register 1 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_data0(self) -> RD_REPEAT_DATA0 {
        unsafe { <RD_REPEAT_DATA0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Register 2 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_data1(self) -> RD_REPEAT_DATA1 {
        unsafe { <RD_REPEAT_DATA1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Register 3 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_data2(self) -> RD_REPEAT_DATA2 {
        unsafe { <RD_REPEAT_DATA2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Register 4 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_data3(self) -> RD_REPEAT_DATA3 {
        unsafe { <RD_REPEAT_DATA3>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Register 5 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_data4(self) -> RD_REPEAT_DATA4 {
        unsafe { <RD_REPEAT_DATA4>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Register 0 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_0(self) -> RD_MAC_SPI_SYS_0 {
        unsafe { <RD_MAC_SPI_SYS_0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Register 1 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_1(self) -> RD_MAC_SPI_SYS_1 {
        unsafe { <RD_MAC_SPI_SYS_1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Register 2 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_2(self) -> RD_MAC_SPI_SYS_2 {
        unsafe { <RD_MAC_SPI_SYS_2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Register 3 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_3(self) -> RD_MAC_SPI_SYS_3 {
        unsafe { <RD_MAC_SPI_SYS_3>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Register 4 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_4(self) -> RD_MAC_SPI_SYS_4 {
        unsafe { <RD_MAC_SPI_SYS_4>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Register 5 of BLOCK1."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_5(self) -> RD_MAC_SPI_SYS_5 {
        unsafe { <RD_MAC_SPI_SYS_5>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c..0x7c - Register %s of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_data_part1_(self, n: usize) -> RD_SYS_DATA_PART1_ {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_SYS_DATA_PART1_>::from_ptr(self.ptr.wrapping_add(92 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x5c..0x7c - Register %s of BLOCK2 (system)."]
    #[inline(always)]
    pub fn rd_sys_data_part1__iter(self) -> crate::ArrayIter<RD_SYS_DATA_PART1_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(92), 4, 8) }
    }
    #[doc = "0x7c..0x9c - Register %s of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data(self, n: usize) -> RD_USR_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_USR_DATA>::from_ptr(self.ptr.wrapping_add(124 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x7c..0x9c - Register %s of BLOCK3 (user)."]
    #[inline(always)]
    pub fn rd_usr_data_iter(self) -> crate::ArrayIter<RD_USR_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(124), 4, 8) }
    }
    #[doc = "0x9c..0xbc - Register %s of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data(self, n: usize) -> RD_KEY0_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY0_DATA>::from_ptr(self.ptr.wrapping_add(156 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x9c..0xbc - Register %s of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub fn rd_key0_data_iter(self) -> crate::ArrayIter<RD_KEY0_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(156), 4, 8) }
    }
    #[doc = "0xbc..0xdc - Register %s of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data(self, n: usize) -> RD_KEY1_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY1_DATA>::from_ptr(self.ptr.wrapping_add(188 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xbc..0xdc - Register %s of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub fn rd_key1_data_iter(self) -> crate::ArrayIter<RD_KEY1_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(188), 4, 8) }
    }
    #[doc = "0xdc..0xfc - Register %s of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data(self, n: usize) -> RD_KEY2_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY2_DATA>::from_ptr(self.ptr.wrapping_add(220 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xdc..0xfc - Register %s of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub fn rd_key2_data_iter(self) -> crate::ArrayIter<RD_KEY2_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(220), 4, 8) }
    }
    #[doc = "0xfc..0x11c - Register %s of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data(self, n: usize) -> RD_KEY3_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY3_DATA>::from_ptr(self.ptr.wrapping_add(252 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0xfc..0x11c - Register %s of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub fn rd_key3_data_iter(self) -> crate::ArrayIter<RD_KEY3_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(252), 4, 8) }
    }
    #[doc = "0x11c..0x13c - Register %s of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data(self, n: usize) -> RD_KEY4_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY4_DATA>::from_ptr(self.ptr.wrapping_add(284 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x11c..0x13c - Register %s of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub fn rd_key4_data_iter(self) -> crate::ArrayIter<RD_KEY4_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(284), 4, 8) }
    }
    #[doc = "0x13c..0x15c - Register %s of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data(self, n: usize) -> RD_KEY5_DATA {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_KEY5_DATA>::from_ptr(self.ptr.wrapping_add(316 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x13c..0x15c - Register %s of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub fn rd_key5_data_iter(self) -> crate::ArrayIter<RD_KEY5_DATA> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(316), 4, 8) }
    }
    #[doc = "0x15c..0x17c - Register %s of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_data_part2_(self, n: usize) -> RD_SYS_DATA_PART2_ {
        #[allow(clippy::no_effect)]
        [(); 8][n];
        unsafe { <RD_SYS_DATA_PART2_>::from_ptr(self.ptr.wrapping_add(348 + n * 4).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x15c..0x17c - Register %s of BLOCK10 (system)."]
    #[inline(always)]
    pub fn rd_sys_data_part2__iter(self) -> crate::ArrayIter<RD_SYS_DATA_PART2_> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(348), 4, 8) }
    }
    #[doc = "0x17c - Programming error record register 0 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err0(self) -> RD_REPEAT_ERR0 {
        unsafe { <RD_REPEAT_ERR0>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - Programming error record register 1 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err1(self) -> RD_REPEAT_ERR1 {
        unsafe { <RD_REPEAT_ERR1>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - Programming error record register 2 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err2(self) -> RD_REPEAT_ERR2 {
        unsafe { <RD_REPEAT_ERR2>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - Programming error record register 3 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err3(self) -> RD_REPEAT_ERR3 {
        unsafe { <RD_REPEAT_ERR3>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x190 - Programming error record register 4 of BLOCK0."]
    #[inline(always)]
    pub const fn rd_repeat_err4(self) -> RD_REPEAT_ERR4 {
        unsafe { <RD_REPEAT_ERR4>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x1c0 - Programming error record register 0 of BLOCK1-10."]
    #[inline(always)]
    pub const fn rd_rs_err0(self) -> RD_RS_ERR0 {
        unsafe { <RD_RS_ERR0>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - Programming error record register 1 of BLOCK1-10."]
    #[inline(always)]
    pub const fn rd_rs_err1(self) -> RD_RS_ERR1 {
        unsafe { <RD_RS_ERR1>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - eFuse clock configuration register."]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - eFuse operation mode configuration register."]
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
    #[doc = "0x1f0 - Configuration register 0 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf0(self) -> WR_TIM_CONF0 {
        unsafe { <WR_TIM_CONF0>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - Configuration register 1 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf1(self) -> WR_TIM_CONF1 {
        unsafe { <WR_TIM_CONF1>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - Configuration register 2 of eFuse programming timing parameters."]
    #[inline(always)]
    pub const fn wr_tim_conf2(self) -> WR_TIM_CONF2 {
        unsafe { <WR_TIM_CONF2>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - Version control register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Register %s that stores data to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_data::R), [`W`](pgm_data::W)."]
pub type PGM_DATA = crate::Reg<pgm_data::PGM_DATA_SPEC>;
#[doc = "Register %s that stores data to be programmed."]
pub mod pgm_data;
#[doc = "Register %s that stores the RS code to be programmed.\n\nRead-write, reset value `0`. Fields: [`R`](pgm_check_value::R), [`W`](pgm_check_value::W)."]
pub type PGM_CHECK_VALUE = crate::Reg<pgm_check_value::PGM_CHECK_VALUE_SPEC>;
#[doc = "Register %s that stores the RS code to be programmed."]
pub mod pgm_check_value;
#[doc = "Register 0 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_wr_dis::R)."]
pub type RD_WR_DIS = crate::Reg<rd_wr_dis::RD_WR_DIS_SPEC>;
#[doc = "Register 0 of BLOCK0."]
pub mod rd_wr_dis;
#[doc = "Register 1 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data0::R)."]
pub type RD_REPEAT_DATA0 = crate::Reg<rd_repeat_data0::RD_REPEAT_DATA0_SPEC>;
#[doc = "Register 1 of BLOCK0."]
pub mod rd_repeat_data0;
#[doc = "Register 2 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data1::R)."]
pub type RD_REPEAT_DATA1 = crate::Reg<rd_repeat_data1::RD_REPEAT_DATA1_SPEC>;
#[doc = "Register 2 of BLOCK0."]
pub mod rd_repeat_data1;
#[doc = "Register 3 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data2::R)."]
pub type RD_REPEAT_DATA2 = crate::Reg<rd_repeat_data2::RD_REPEAT_DATA2_SPEC>;
#[doc = "Register 3 of BLOCK0."]
pub mod rd_repeat_data2;
#[doc = "Register 4 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data3::R)."]
pub type RD_REPEAT_DATA3 = crate::Reg<rd_repeat_data3::RD_REPEAT_DATA3_SPEC>;
#[doc = "Register 4 of BLOCK0."]
pub mod rd_repeat_data3;
#[doc = "Register 5 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data4::R)."]
pub type RD_REPEAT_DATA4 = crate::Reg<rd_repeat_data4::RD_REPEAT_DATA4_SPEC>;
#[doc = "Register 5 of BLOCK0."]
pub mod rd_repeat_data4;
#[doc = "Register 0 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_0::R)."]
pub type RD_MAC_SPI_SYS_0 = crate::Reg<rd_mac_spi_sys_0::RD_MAC_SPI_SYS_0_SPEC>;
#[doc = "Register 0 of BLOCK1."]
pub mod rd_mac_spi_sys_0;
#[doc = "Register 1 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_1::R)."]
pub type RD_MAC_SPI_SYS_1 = crate::Reg<rd_mac_spi_sys_1::RD_MAC_SPI_SYS_1_SPEC>;
#[doc = "Register 1 of BLOCK1."]
pub mod rd_mac_spi_sys_1;
#[doc = "Register 2 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_2::R)."]
pub type RD_MAC_SPI_SYS_2 = crate::Reg<rd_mac_spi_sys_2::RD_MAC_SPI_SYS_2_SPEC>;
#[doc = "Register 2 of BLOCK1."]
pub mod rd_mac_spi_sys_2;
#[doc = "Register 3 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_3::R)."]
pub type RD_MAC_SPI_SYS_3 = crate::Reg<rd_mac_spi_sys_3::RD_MAC_SPI_SYS_3_SPEC>;
#[doc = "Register 3 of BLOCK1."]
pub mod rd_mac_spi_sys_3;
#[doc = "Register 4 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_4::R)."]
pub type RD_MAC_SPI_SYS_4 = crate::Reg<rd_mac_spi_sys_4::RD_MAC_SPI_SYS_4_SPEC>;
#[doc = "Register 4 of BLOCK1."]
pub mod rd_mac_spi_sys_4;
#[doc = "Register 5 of BLOCK1.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_5::R)."]
pub type RD_MAC_SPI_SYS_5 = crate::Reg<rd_mac_spi_sys_5::RD_MAC_SPI_SYS_5_SPEC>;
#[doc = "Register 5 of BLOCK1."]
pub mod rd_mac_spi_sys_5;
#[doc = "Register %s of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_data_part1_::R)."]
pub type RD_SYS_DATA_PART1_ = crate::Reg<rd_sys_data_part1_::RD_SYS_DATA_PART1__SPEC>;
#[doc = "Register %s of BLOCK2 (system)."]
pub mod rd_sys_data_part1_;
#[doc = "Register %s of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data::R)."]
pub type RD_USR_DATA = crate::Reg<rd_usr_data::RD_USR_DATA_SPEC>;
#[doc = "Register %s of BLOCK3 (user)."]
pub mod rd_usr_data;
#[doc = "Register %s of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data::R)."]
pub type RD_KEY0_DATA = crate::Reg<rd_key0_data::RD_KEY0_DATA_SPEC>;
#[doc = "Register %s of BLOCK4 (KEY0)."]
pub mod rd_key0_data;
#[doc = "Register %s of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data::R)."]
pub type RD_KEY1_DATA = crate::Reg<rd_key1_data::RD_KEY1_DATA_SPEC>;
#[doc = "Register %s of BLOCK5 (KEY1)."]
pub mod rd_key1_data;
#[doc = "Register %s of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data::R)."]
pub type RD_KEY2_DATA = crate::Reg<rd_key2_data::RD_KEY2_DATA_SPEC>;
#[doc = "Register %s of BLOCK6 (KEY2)."]
pub mod rd_key2_data;
#[doc = "Register %s of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data::R)."]
pub type RD_KEY3_DATA = crate::Reg<rd_key3_data::RD_KEY3_DATA_SPEC>;
#[doc = "Register %s of BLOCK7 (KEY3)."]
pub mod rd_key3_data;
#[doc = "Register %s of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data::R)."]
pub type RD_KEY4_DATA = crate::Reg<rd_key4_data::RD_KEY4_DATA_SPEC>;
#[doc = "Register %s of BLOCK8 (KEY4)."]
pub mod rd_key4_data;
#[doc = "Register %s of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data::R)."]
pub type RD_KEY5_DATA = crate::Reg<rd_key5_data::RD_KEY5_DATA_SPEC>;
#[doc = "Register %s of BLOCK9 (KEY5)."]
pub mod rd_key5_data;
#[doc = "Register %s of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_data_part2_::R)."]
pub type RD_SYS_DATA_PART2_ = crate::Reg<rd_sys_data_part2_::RD_SYS_DATA_PART2__SPEC>;
#[doc = "Register %s of BLOCK10 (system)."]
pub mod rd_sys_data_part2_;
#[doc = "Programming error record register 0 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err0::R)."]
pub type RD_REPEAT_ERR0 = crate::Reg<rd_repeat_err0::RD_REPEAT_ERR0_SPEC>;
#[doc = "Programming error record register 0 of BLOCK0."]
pub mod rd_repeat_err0;
#[doc = "Programming error record register 1 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err1::R)."]
pub type RD_REPEAT_ERR1 = crate::Reg<rd_repeat_err1::RD_REPEAT_ERR1_SPEC>;
#[doc = "Programming error record register 1 of BLOCK0."]
pub mod rd_repeat_err1;
#[doc = "Programming error record register 2 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err2::R)."]
pub type RD_REPEAT_ERR2 = crate::Reg<rd_repeat_err2::RD_REPEAT_ERR2_SPEC>;
#[doc = "Programming error record register 2 of BLOCK0."]
pub mod rd_repeat_err2;
#[doc = "Programming error record register 3 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err3::R)."]
pub type RD_REPEAT_ERR3 = crate::Reg<rd_repeat_err3::RD_REPEAT_ERR3_SPEC>;
#[doc = "Programming error record register 3 of BLOCK0."]
pub mod rd_repeat_err3;
#[doc = "Programming error record register 4 of BLOCK0.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_err4::R)."]
pub type RD_REPEAT_ERR4 = crate::Reg<rd_repeat_err4::RD_REPEAT_ERR4_SPEC>;
#[doc = "Programming error record register 4 of BLOCK0."]
pub mod rd_repeat_err4;
#[doc = "Programming error record register 0 of BLOCK1-10.\n\nRead-only, reset value `0`. Fields: [`R`](rd_rs_err0::R)."]
pub type RD_RS_ERR0 = crate::Reg<rd_rs_err0::RD_RS_ERR0_SPEC>;
#[doc = "Programming error record register 0 of BLOCK1-10."]
pub mod rd_rs_err0;
#[doc = "Programming error record register 1 of BLOCK1-10.\n\nRead-only, reset value `0`. Fields: [`R`](rd_rs_err1::R)."]
pub type RD_RS_ERR1 = crate::Reg<rd_rs_err1::RD_RS_ERR1_SPEC>;
#[doc = "Programming error record register 1 of BLOCK1-10."]
pub mod rd_rs_err1;
#[doc = "eFuse clock configuration register.\n\nRead-write, reset value `0x02`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "eFuse clock configuration register."]
pub mod clk;
#[doc = "eFuse operation mode configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = "eFuse operation mode configuration register."]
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
#[doc = "Controls the eFuse programming voltage.\n\nRead-write, reset value `0x0001_fe1c`. Fields: [`R`](dac_conf::R), [`W`](dac_conf::W)."]
pub type DAC_CONF = crate::Reg<dac_conf::DAC_CONF_SPEC>;
#[doc = "Controls the eFuse programming voltage."]
pub mod dac_conf;
#[doc = "Configures read timing parameters.\n\nRead-write, reset value `0x1201_0101`. Fields: [`R`](rd_tim_conf::R), [`W`](rd_tim_conf::W)."]
pub type RD_TIM_CONF = crate::Reg<rd_tim_conf::RD_TIM_CONF_SPEC>;
#[doc = "Configures read timing parameters."]
pub mod rd_tim_conf;
#[doc = "Configuration register 0 of eFuse programming timing parameters.\n\nRead-write, reset value `0x00c8_0101`. Fields: [`R`](wr_tim_conf0::R), [`W`](wr_tim_conf0::W)."]
pub type WR_TIM_CONF0 = crate::Reg<wr_tim_conf0::WR_TIM_CONF0_SPEC>;
#[doc = "Configuration register 0 of eFuse programming timing parameters."]
pub mod wr_tim_conf0;
#[doc = "Configuration register 1 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0028_8001`. Fields: [`R`](wr_tim_conf1::R), [`W`](wr_tim_conf1::W)."]
pub type WR_TIM_CONF1 = crate::Reg<wr_tim_conf1::WR_TIM_CONF1_SPEC>;
#[doc = "Configuration register 1 of eFuse programming timing parameters."]
pub mod wr_tim_conf1;
#[doc = "Configuration register 2 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0190`. Fields: [`R`](wr_tim_conf2::R), [`W`](wr_tim_conf2::W)."]
pub type WR_TIM_CONF2 = crate::Reg<wr_tim_conf2::WR_TIM_CONF2_SPEC>;
#[doc = "Configuration register 2 of eFuse programming timing parameters."]
pub mod wr_tim_conf2;
pub use crate::aes::{date, DATE};
