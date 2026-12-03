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
    #[doc = "0x34 - BLOCK0 data register 2."]
    #[inline(always)]
    pub const fn rd_repeat_data1(self) -> RD_REPEAT_DATA1 {
        unsafe { <RD_REPEAT_DATA1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - BLOCK0 data register 3."]
    #[inline(always)]
    pub const fn rd_repeat_data2(self) -> RD_REPEAT_DATA2 {
        unsafe { <RD_REPEAT_DATA2>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - BLOCK0 data register 4."]
    #[inline(always)]
    pub const fn rd_repeat_data3(self) -> RD_REPEAT_DATA3 {
        unsafe { <RD_REPEAT_DATA3>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - BLOCK0 data register 5."]
    #[inline(always)]
    pub const fn rd_repeat_data4(self) -> RD_REPEAT_DATA4 {
        unsafe { <RD_REPEAT_DATA4>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_0(self) -> RD_MAC_SPI_SYS_0 {
        unsafe { <RD_MAC_SPI_SYS_0>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_1(self) -> RD_MAC_SPI_SYS_1 {
        unsafe { <RD_MAC_SPI_SYS_1>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_2(self) -> RD_MAC_SPI_SYS_2 {
        unsafe { <RD_MAC_SPI_SYS_2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_3(self) -> RD_MAC_SPI_SYS_3 {
        unsafe { <RD_MAC_SPI_SYS_3>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_4(self) -> RD_MAC_SPI_SYS_4 {
        unsafe { <RD_MAC_SPI_SYS_4>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - BLOCK1 data register $n."]
    #[inline(always)]
    pub const fn rd_mac_spi_sys_5(self) -> RD_MAC_SPI_SYS_5 {
        unsafe { <RD_MAC_SPI_SYS_5>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data0(self) -> RD_SYS_PART1_DATA0 {
        unsafe { <RD_SYS_PART1_DATA0>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data1(self) -> RD_SYS_PART1_DATA1 {
        unsafe { <RD_SYS_PART1_DATA1>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data2(self) -> RD_SYS_PART1_DATA2 {
        unsafe { <RD_SYS_PART1_DATA2>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data3(self) -> RD_SYS_PART1_DATA3 {
        unsafe { <RD_SYS_PART1_DATA3>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data4(self) -> RD_SYS_PART1_DATA4 {
        unsafe { <RD_SYS_PART1_DATA4>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data5(self) -> RD_SYS_PART1_DATA5 {
        unsafe { <RD_SYS_PART1_DATA5>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data6(self) -> RD_SYS_PART1_DATA6 {
        unsafe { <RD_SYS_PART1_DATA6>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Register $n of BLOCK2 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part1_data7(self) -> RD_SYS_PART1_DATA7 {
        unsafe { <RD_SYS_PART1_DATA7>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data0(self) -> RD_USR_DATA0 {
        unsafe { <RD_USR_DATA0>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data1(self) -> RD_USR_DATA1 {
        unsafe { <RD_USR_DATA1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data2(self) -> RD_USR_DATA2 {
        unsafe { <RD_USR_DATA2>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data3(self) -> RD_USR_DATA3 {
        unsafe { <RD_USR_DATA3>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data4(self) -> RD_USR_DATA4 {
        unsafe { <RD_USR_DATA4>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data5(self) -> RD_USR_DATA5 {
        unsafe { <RD_USR_DATA5>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data6(self) -> RD_USR_DATA6 {
        unsafe { <RD_USR_DATA6>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Register $n of BLOCK3 (user)."]
    #[inline(always)]
    pub const fn rd_usr_data7(self) -> RD_USR_DATA7 {
        unsafe { <RD_USR_DATA7>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data0(self) -> RD_KEY0_DATA0 {
        unsafe { <RD_KEY0_DATA0>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data1(self) -> RD_KEY0_DATA1 {
        unsafe { <RD_KEY0_DATA1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data2(self) -> RD_KEY0_DATA2 {
        unsafe { <RD_KEY0_DATA2>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data3(self) -> RD_KEY0_DATA3 {
        unsafe { <RD_KEY0_DATA3>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data4(self) -> RD_KEY0_DATA4 {
        unsafe { <RD_KEY0_DATA4>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data5(self) -> RD_KEY0_DATA5 {
        unsafe { <RD_KEY0_DATA5>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data6(self) -> RD_KEY0_DATA6 {
        unsafe { <RD_KEY0_DATA6>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Register $n of BLOCK4 (KEY0)."]
    #[inline(always)]
    pub const fn rd_key0_data7(self) -> RD_KEY0_DATA7 {
        unsafe { <RD_KEY0_DATA7>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data0(self) -> RD_KEY1_DATA0 {
        unsafe { <RD_KEY1_DATA0>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data1(self) -> RD_KEY1_DATA1 {
        unsafe { <RD_KEY1_DATA1>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data2(self) -> RD_KEY1_DATA2 {
        unsafe { <RD_KEY1_DATA2>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data3(self) -> RD_KEY1_DATA3 {
        unsafe { <RD_KEY1_DATA3>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data4(self) -> RD_KEY1_DATA4 {
        unsafe { <RD_KEY1_DATA4>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data5(self) -> RD_KEY1_DATA5 {
        unsafe { <RD_KEY1_DATA5>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data6(self) -> RD_KEY1_DATA6 {
        unsafe { <RD_KEY1_DATA6>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Register $n of BLOCK5 (KEY1)."]
    #[inline(always)]
    pub const fn rd_key1_data7(self) -> RD_KEY1_DATA7 {
        unsafe { <RD_KEY1_DATA7>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data0(self) -> RD_KEY2_DATA0 {
        unsafe { <RD_KEY2_DATA0>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data1(self) -> RD_KEY2_DATA1 {
        unsafe { <RD_KEY2_DATA1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data2(self) -> RD_KEY2_DATA2 {
        unsafe { <RD_KEY2_DATA2>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data3(self) -> RD_KEY2_DATA3 {
        unsafe { <RD_KEY2_DATA3>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data4(self) -> RD_KEY2_DATA4 {
        unsafe { <RD_KEY2_DATA4>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data5(self) -> RD_KEY2_DATA5 {
        unsafe { <RD_KEY2_DATA5>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data6(self) -> RD_KEY2_DATA6 {
        unsafe { <RD_KEY2_DATA6>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Register $n of BLOCK6 (KEY2)."]
    #[inline(always)]
    pub const fn rd_key2_data7(self) -> RD_KEY2_DATA7 {
        unsafe { <RD_KEY2_DATA7>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data0(self) -> RD_KEY3_DATA0 {
        unsafe { <RD_KEY3_DATA0>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data1(self) -> RD_KEY3_DATA1 {
        unsafe { <RD_KEY3_DATA1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data2(self) -> RD_KEY3_DATA2 {
        unsafe { <RD_KEY3_DATA2>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data3(self) -> RD_KEY3_DATA3 {
        unsafe { <RD_KEY3_DATA3>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data4(self) -> RD_KEY3_DATA4 {
        unsafe { <RD_KEY3_DATA4>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data5(self) -> RD_KEY3_DATA5 {
        unsafe { <RD_KEY3_DATA5>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data6(self) -> RD_KEY3_DATA6 {
        unsafe { <RD_KEY3_DATA6>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Register $n of BLOCK7 (KEY3)."]
    #[inline(always)]
    pub const fn rd_key3_data7(self) -> RD_KEY3_DATA7 {
        unsafe { <RD_KEY3_DATA7>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data0(self) -> RD_KEY4_DATA0 {
        unsafe { <RD_KEY4_DATA0>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data1(self) -> RD_KEY4_DATA1 {
        unsafe { <RD_KEY4_DATA1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data2(self) -> RD_KEY4_DATA2 {
        unsafe { <RD_KEY4_DATA2>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data3(self) -> RD_KEY4_DATA3 {
        unsafe { <RD_KEY4_DATA3>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data4(self) -> RD_KEY4_DATA4 {
        unsafe { <RD_KEY4_DATA4>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data5(self) -> RD_KEY4_DATA5 {
        unsafe { <RD_KEY4_DATA5>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data6(self) -> RD_KEY4_DATA6 {
        unsafe { <RD_KEY4_DATA6>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - Register $n of BLOCK8 (KEY4)."]
    #[inline(always)]
    pub const fn rd_key4_data7(self) -> RD_KEY4_DATA7 {
        unsafe { <RD_KEY4_DATA7>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data0(self) -> RD_KEY5_DATA0 {
        unsafe { <RD_KEY5_DATA0>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data1(self) -> RD_KEY5_DATA1 {
        unsafe { <RD_KEY5_DATA1>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data2(self) -> RD_KEY5_DATA2 {
        unsafe { <RD_KEY5_DATA2>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data3(self) -> RD_KEY5_DATA3 {
        unsafe { <RD_KEY5_DATA3>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data4(self) -> RD_KEY5_DATA4 {
        unsafe { <RD_KEY5_DATA4>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data5(self) -> RD_KEY5_DATA5 {
        unsafe { <RD_KEY5_DATA5>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data6(self) -> RD_KEY5_DATA6 {
        unsafe { <RD_KEY5_DATA6>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_key5_data7(self) -> RD_KEY5_DATA7 {
        unsafe { <RD_KEY5_DATA7>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data0(self) -> RD_SYS_PART2_DATA0 {
        unsafe { <RD_SYS_PART2_DATA0>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Register $n of BLOCK9 (KEY5)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data1(self) -> RD_SYS_PART2_DATA1 {
        unsafe { <RD_SYS_PART2_DATA1>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data2(self) -> RD_SYS_PART2_DATA2 {
        unsafe { <RD_SYS_PART2_DATA2>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data3(self) -> RD_SYS_PART2_DATA3 {
        unsafe { <RD_SYS_PART2_DATA3>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data4(self) -> RD_SYS_PART2_DATA4 {
        unsafe { <RD_SYS_PART2_DATA4>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data5(self) -> RD_SYS_PART2_DATA5 {
        unsafe { <RD_SYS_PART2_DATA5>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data6(self) -> RD_SYS_PART2_DATA6 {
        unsafe { <RD_SYS_PART2_DATA6>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Register $n of BLOCK10 (system)."]
    #[inline(always)]
    pub const fn rd_sys_part2_data7(self) -> RD_SYS_PART2_DATA7 {
        unsafe { <RD_SYS_PART2_DATA7>::from_ptr(self.ptr.wrapping_add(376).cast()) }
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
#[doc = "BLOCK0 data register 2.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data1::R)."]
pub type RD_REPEAT_DATA1 = crate::Reg<rd_repeat_data1::RD_REPEAT_DATA1_SPEC>;
#[doc = "BLOCK0 data register 2."]
pub mod rd_repeat_data1;
#[doc = "BLOCK0 data register 3.\n\nRead-only, reset value `0x0008_0000`. Fields: [`R`](rd_repeat_data2::R)."]
pub type RD_REPEAT_DATA2 = crate::Reg<rd_repeat_data2::RD_REPEAT_DATA2_SPEC>;
#[doc = "BLOCK0 data register 3."]
pub mod rd_repeat_data2;
#[doc = "BLOCK0 data register 4.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data3::R)."]
pub type RD_REPEAT_DATA3 = crate::Reg<rd_repeat_data3::RD_REPEAT_DATA3_SPEC>;
#[doc = "BLOCK0 data register 4."]
pub mod rd_repeat_data3;
#[doc = "BLOCK0 data register 5.\n\nRead-only, reset value `0`. Fields: [`R`](rd_repeat_data4::R)."]
pub type RD_REPEAT_DATA4 = crate::Reg<rd_repeat_data4::RD_REPEAT_DATA4_SPEC>;
#[doc = "BLOCK0 data register 5."]
pub mod rd_repeat_data4;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_0::R)."]
pub type RD_MAC_SPI_SYS_0 = crate::Reg<rd_mac_spi_sys_0::RD_MAC_SPI_SYS_0_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_0;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_1::R)."]
pub type RD_MAC_SPI_SYS_1 = crate::Reg<rd_mac_spi_sys_1::RD_MAC_SPI_SYS_1_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_1;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_2::R)."]
pub type RD_MAC_SPI_SYS_2 = crate::Reg<rd_mac_spi_sys_2::RD_MAC_SPI_SYS_2_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_2;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_3::R)."]
pub type RD_MAC_SPI_SYS_3 = crate::Reg<rd_mac_spi_sys_3::RD_MAC_SPI_SYS_3_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_3;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_4::R)."]
pub type RD_MAC_SPI_SYS_4 = crate::Reg<rd_mac_spi_sys_4::RD_MAC_SPI_SYS_4_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_4;
#[doc = "BLOCK1 data register $n.\n\nRead-only, reset value `0`. Fields: [`R`](rd_mac_spi_sys_5::R)."]
pub type RD_MAC_SPI_SYS_5 = crate::Reg<rd_mac_spi_sys_5::RD_MAC_SPI_SYS_5_SPEC>;
#[doc = "BLOCK1 data register $n."]
pub mod rd_mac_spi_sys_5;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data0::R)."]
pub type RD_SYS_PART1_DATA0 = crate::Reg<rd_sys_part1_data0::RD_SYS_PART1_DATA0_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data0;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data1::R)."]
pub type RD_SYS_PART1_DATA1 = crate::Reg<rd_sys_part1_data1::RD_SYS_PART1_DATA1_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data1;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data2::R)."]
pub type RD_SYS_PART1_DATA2 = crate::Reg<rd_sys_part1_data2::RD_SYS_PART1_DATA2_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data2;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data3::R)."]
pub type RD_SYS_PART1_DATA3 = crate::Reg<rd_sys_part1_data3::RD_SYS_PART1_DATA3_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data3;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data4::R)."]
pub type RD_SYS_PART1_DATA4 = crate::Reg<rd_sys_part1_data4::RD_SYS_PART1_DATA4_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data4;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data5::R)."]
pub type RD_SYS_PART1_DATA5 = crate::Reg<rd_sys_part1_data5::RD_SYS_PART1_DATA5_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data5;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data6::R)."]
pub type RD_SYS_PART1_DATA6 = crate::Reg<rd_sys_part1_data6::RD_SYS_PART1_DATA6_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data6;
#[doc = "Register $n of BLOCK2 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part1_data7::R)."]
pub type RD_SYS_PART1_DATA7 = crate::Reg<rd_sys_part1_data7::RD_SYS_PART1_DATA7_SPEC>;
#[doc = "Register $n of BLOCK2 (system)."]
pub mod rd_sys_part1_data7;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data0::R)."]
pub type RD_USR_DATA0 = crate::Reg<rd_usr_data0::RD_USR_DATA0_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data0;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data1::R)."]
pub type RD_USR_DATA1 = crate::Reg<rd_usr_data1::RD_USR_DATA1_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data1;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data2::R)."]
pub type RD_USR_DATA2 = crate::Reg<rd_usr_data2::RD_USR_DATA2_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data2;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data3::R)."]
pub type RD_USR_DATA3 = crate::Reg<rd_usr_data3::RD_USR_DATA3_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data3;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data4::R)."]
pub type RD_USR_DATA4 = crate::Reg<rd_usr_data4::RD_USR_DATA4_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data4;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data5::R)."]
pub type RD_USR_DATA5 = crate::Reg<rd_usr_data5::RD_USR_DATA5_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data5;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data6::R)."]
pub type RD_USR_DATA6 = crate::Reg<rd_usr_data6::RD_USR_DATA6_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data6;
#[doc = "Register $n of BLOCK3 (user).\n\nRead-only, reset value `0`. Fields: [`R`](rd_usr_data7::R)."]
pub type RD_USR_DATA7 = crate::Reg<rd_usr_data7::RD_USR_DATA7_SPEC>;
#[doc = "Register $n of BLOCK3 (user)."]
pub mod rd_usr_data7;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data0::R)."]
pub type RD_KEY0_DATA0 = crate::Reg<rd_key0_data0::RD_KEY0_DATA0_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data0;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data1::R)."]
pub type RD_KEY0_DATA1 = crate::Reg<rd_key0_data1::RD_KEY0_DATA1_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data1;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data2::R)."]
pub type RD_KEY0_DATA2 = crate::Reg<rd_key0_data2::RD_KEY0_DATA2_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data2;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data3::R)."]
pub type RD_KEY0_DATA3 = crate::Reg<rd_key0_data3::RD_KEY0_DATA3_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data3;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data4::R)."]
pub type RD_KEY0_DATA4 = crate::Reg<rd_key0_data4::RD_KEY0_DATA4_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data4;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data5::R)."]
pub type RD_KEY0_DATA5 = crate::Reg<rd_key0_data5::RD_KEY0_DATA5_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data5;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data6::R)."]
pub type RD_KEY0_DATA6 = crate::Reg<rd_key0_data6::RD_KEY0_DATA6_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data6;
#[doc = "Register $n of BLOCK4 (KEY0).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key0_data7::R)."]
pub type RD_KEY0_DATA7 = crate::Reg<rd_key0_data7::RD_KEY0_DATA7_SPEC>;
#[doc = "Register $n of BLOCK4 (KEY0)."]
pub mod rd_key0_data7;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data0::R)."]
pub type RD_KEY1_DATA0 = crate::Reg<rd_key1_data0::RD_KEY1_DATA0_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data0;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data1::R)."]
pub type RD_KEY1_DATA1 = crate::Reg<rd_key1_data1::RD_KEY1_DATA1_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data1;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data2::R)."]
pub type RD_KEY1_DATA2 = crate::Reg<rd_key1_data2::RD_KEY1_DATA2_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data2;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data3::R)."]
pub type RD_KEY1_DATA3 = crate::Reg<rd_key1_data3::RD_KEY1_DATA3_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data3;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data4::R)."]
pub type RD_KEY1_DATA4 = crate::Reg<rd_key1_data4::RD_KEY1_DATA4_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data4;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data5::R)."]
pub type RD_KEY1_DATA5 = crate::Reg<rd_key1_data5::RD_KEY1_DATA5_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data5;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data6::R)."]
pub type RD_KEY1_DATA6 = crate::Reg<rd_key1_data6::RD_KEY1_DATA6_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data6;
#[doc = "Register $n of BLOCK5 (KEY1).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key1_data7::R)."]
pub type RD_KEY1_DATA7 = crate::Reg<rd_key1_data7::RD_KEY1_DATA7_SPEC>;
#[doc = "Register $n of BLOCK5 (KEY1)."]
pub mod rd_key1_data7;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data0::R)."]
pub type RD_KEY2_DATA0 = crate::Reg<rd_key2_data0::RD_KEY2_DATA0_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data0;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data1::R)."]
pub type RD_KEY2_DATA1 = crate::Reg<rd_key2_data1::RD_KEY2_DATA1_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data1;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data2::R)."]
pub type RD_KEY2_DATA2 = crate::Reg<rd_key2_data2::RD_KEY2_DATA2_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data2;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data3::R)."]
pub type RD_KEY2_DATA3 = crate::Reg<rd_key2_data3::RD_KEY2_DATA3_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data3;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data4::R)."]
pub type RD_KEY2_DATA4 = crate::Reg<rd_key2_data4::RD_KEY2_DATA4_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data4;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data5::R)."]
pub type RD_KEY2_DATA5 = crate::Reg<rd_key2_data5::RD_KEY2_DATA5_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data5;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data6::R)."]
pub type RD_KEY2_DATA6 = crate::Reg<rd_key2_data6::RD_KEY2_DATA6_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data6;
#[doc = "Register $n of BLOCK6 (KEY2).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key2_data7::R)."]
pub type RD_KEY2_DATA7 = crate::Reg<rd_key2_data7::RD_KEY2_DATA7_SPEC>;
#[doc = "Register $n of BLOCK6 (KEY2)."]
pub mod rd_key2_data7;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data0::R)."]
pub type RD_KEY3_DATA0 = crate::Reg<rd_key3_data0::RD_KEY3_DATA0_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data0;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data1::R)."]
pub type RD_KEY3_DATA1 = crate::Reg<rd_key3_data1::RD_KEY3_DATA1_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data1;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data2::R)."]
pub type RD_KEY3_DATA2 = crate::Reg<rd_key3_data2::RD_KEY3_DATA2_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data2;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data3::R)."]
pub type RD_KEY3_DATA3 = crate::Reg<rd_key3_data3::RD_KEY3_DATA3_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data3;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data4::R)."]
pub type RD_KEY3_DATA4 = crate::Reg<rd_key3_data4::RD_KEY3_DATA4_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data4;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data5::R)."]
pub type RD_KEY3_DATA5 = crate::Reg<rd_key3_data5::RD_KEY3_DATA5_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data5;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data6::R)."]
pub type RD_KEY3_DATA6 = crate::Reg<rd_key3_data6::RD_KEY3_DATA6_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data6;
#[doc = "Register $n of BLOCK7 (KEY3).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key3_data7::R)."]
pub type RD_KEY3_DATA7 = crate::Reg<rd_key3_data7::RD_KEY3_DATA7_SPEC>;
#[doc = "Register $n of BLOCK7 (KEY3)."]
pub mod rd_key3_data7;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data0::R)."]
pub type RD_KEY4_DATA0 = crate::Reg<rd_key4_data0::RD_KEY4_DATA0_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data0;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data1::R)."]
pub type RD_KEY4_DATA1 = crate::Reg<rd_key4_data1::RD_KEY4_DATA1_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data1;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data2::R)."]
pub type RD_KEY4_DATA2 = crate::Reg<rd_key4_data2::RD_KEY4_DATA2_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data2;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data3::R)."]
pub type RD_KEY4_DATA3 = crate::Reg<rd_key4_data3::RD_KEY4_DATA3_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data3;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data4::R)."]
pub type RD_KEY4_DATA4 = crate::Reg<rd_key4_data4::RD_KEY4_DATA4_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data4;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data5::R)."]
pub type RD_KEY4_DATA5 = crate::Reg<rd_key4_data5::RD_KEY4_DATA5_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data5;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data6::R)."]
pub type RD_KEY4_DATA6 = crate::Reg<rd_key4_data6::RD_KEY4_DATA6_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data6;
#[doc = "Register $n of BLOCK8 (KEY4).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key4_data7::R)."]
pub type RD_KEY4_DATA7 = crate::Reg<rd_key4_data7::RD_KEY4_DATA7_SPEC>;
#[doc = "Register $n of BLOCK8 (KEY4)."]
pub mod rd_key4_data7;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data0::R)."]
pub type RD_KEY5_DATA0 = crate::Reg<rd_key5_data0::RD_KEY5_DATA0_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data0;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data1::R)."]
pub type RD_KEY5_DATA1 = crate::Reg<rd_key5_data1::RD_KEY5_DATA1_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data1;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data2::R)."]
pub type RD_KEY5_DATA2 = crate::Reg<rd_key5_data2::RD_KEY5_DATA2_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data2;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data3::R)."]
pub type RD_KEY5_DATA3 = crate::Reg<rd_key5_data3::RD_KEY5_DATA3_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data3;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data4::R)."]
pub type RD_KEY5_DATA4 = crate::Reg<rd_key5_data4::RD_KEY5_DATA4_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data4;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data5::R)."]
pub type RD_KEY5_DATA5 = crate::Reg<rd_key5_data5::RD_KEY5_DATA5_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data5;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data6::R)."]
pub type RD_KEY5_DATA6 = crate::Reg<rd_key5_data6::RD_KEY5_DATA6_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data6;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_key5_data7::R)."]
pub type RD_KEY5_DATA7 = crate::Reg<rd_key5_data7::RD_KEY5_DATA7_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_key5_data7;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data0::R)."]
pub type RD_SYS_PART2_DATA0 = crate::Reg<rd_sys_part2_data0::RD_SYS_PART2_DATA0_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data0;
#[doc = "Register $n of BLOCK9 (KEY5).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data1::R)."]
pub type RD_SYS_PART2_DATA1 = crate::Reg<rd_sys_part2_data1::RD_SYS_PART2_DATA1_SPEC>;
#[doc = "Register $n of BLOCK9 (KEY5)."]
pub mod rd_sys_part2_data1;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data2::R)."]
pub type RD_SYS_PART2_DATA2 = crate::Reg<rd_sys_part2_data2::RD_SYS_PART2_DATA2_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data2;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data3::R)."]
pub type RD_SYS_PART2_DATA3 = crate::Reg<rd_sys_part2_data3::RD_SYS_PART2_DATA3_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data3;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data4::R)."]
pub type RD_SYS_PART2_DATA4 = crate::Reg<rd_sys_part2_data4::RD_SYS_PART2_DATA4_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data4;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data5::R)."]
pub type RD_SYS_PART2_DATA5 = crate::Reg<rd_sys_part2_data5::RD_SYS_PART2_DATA5_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data5;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data6::R)."]
pub type RD_SYS_PART2_DATA6 = crate::Reg<rd_sys_part2_data6::RD_SYS_PART2_DATA6_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data6;
#[doc = "Register $n of BLOCK10 (system).\n\nRead-only, reset value `0`. Fields: [`R`](rd_sys_part2_data7::R)."]
pub type RD_SYS_PART2_DATA7 = crate::Reg<rd_sys_part2_data7::RD_SYS_PART2_DATA7_SPEC>;
#[doc = "Register $n of BLOCK10 (system)."]
pub mod rd_sys_part2_data7;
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
#[doc = "Configures read timing parameters.\n\nRead-write, reset value `0x1201_0201`. Fields: [`R`](rd_tim_conf::R), [`W`](rd_tim_conf::W)."]
pub type RD_TIM_CONF = crate::Reg<rd_tim_conf::RD_TIM_CONF_SPEC>;
#[doc = "Configures read timing parameters."]
pub mod rd_tim_conf;
#[doc = "Configurarion register 1 of eFuse programming timing parameters.\n\nRead-write, reset value `0x0130_0001`. Fields: [`R`](wr_tim_conf1::R), [`W`](wr_tim_conf1::W)."]
pub type WR_TIM_CONF1 = crate::Reg<wr_tim_conf1::WR_TIM_CONF1_SPEC>;
#[doc = "Configurarion register 1 of eFuse programming timing parameters."]
pub mod wr_tim_conf1;
#[doc = "Configurarion register 2 of eFuse programming timing parameters.\n\nRead-write, reset value `0x00c8_0190`. Fields: [`R`](wr_tim_conf2::R), [`W`](wr_tim_conf2::W)."]
pub type WR_TIM_CONF2 = crate::Reg<wr_tim_conf2::WR_TIM_CONF2_SPEC>;
#[doc = "Configurarion register 2 of eFuse programming timing parameters."]
pub mod wr_tim_conf2;
#[doc = "Configurarion register0 of eFuse programming time parameters and rs bypass operation.\n\nRead-write, reset value `0x2000`. Fields: [`R`](wr_tim_conf0_rs_bypass::R), [`W`](wr_tim_conf0_rs_bypass::W)."]
pub type WR_TIM_CONF0_RS_BYPASS = crate::Reg<wr_tim_conf0_rs_bypass::WR_TIM_CONF0_RS_BYPASS_SPEC>;
#[doc = "Configurarion register0 of eFuse programming time parameters and rs bypass operation."]
pub mod wr_tim_conf0_rs_bypass;
pub use crate::aes::{date, DATE};
