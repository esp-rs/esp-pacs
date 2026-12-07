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
    #[doc = "0x00 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_high0(self) -> PMUP_BITMAP_HIGH0 {
        unsafe { <PMUP_BITMAP_HIGH0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_high1(self) -> PMUP_BITMAP_HIGH1 {
        unsafe { <PMUP_BITMAP_HIGH1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_high2(self) -> PMUP_BITMAP_HIGH2 {
        unsafe { <PMUP_BITMAP_HIGH2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_high3(self) -> PMUP_BITMAP_HIGH3 {
        unsafe { <PMUP_BITMAP_HIGH3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_high4(self) -> PMUP_BITMAP_HIGH4 {
        unsafe { <PMUP_BITMAP_HIGH4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_low0(self) -> PMUP_BITMAP_LOW0 {
        unsafe { <PMUP_BITMAP_LOW0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_low1(self) -> PMUP_BITMAP_LOW1 {
        unsafe { <PMUP_BITMAP_LOW1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_low2(self) -> PMUP_BITMAP_LOW2 {
        unsafe { <PMUP_BITMAP_LOW2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_low3(self) -> PMUP_BITMAP_LOW3 {
        unsafe { <PMUP_BITMAP_LOW3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - select valid pvt channel"]
    #[inline(always)]
    pub const fn pmup_bitmap_low4(self) -> PMUP_BITMAP_LOW4 {
        unsafe { <PMUP_BITMAP_LOW4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - configure pump drv"]
    #[inline(always)]
    pub const fn pmup_drv_cfg(self) -> PMUP_DRV_CFG {
        unsafe { <PMUP_DRV_CFG>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - configure the code of valid pump channel code"]
    #[inline(always)]
    pub const fn pmup_channel_cfg(self) -> PMUP_CHANNEL_CFG {
        unsafe { <PMUP_CHANNEL_CFG>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - configure pvt clk"]
    #[inline(always)]
    pub const fn clk_cfg(self) -> CLK_CFG {
        unsafe { <CLK_CFG>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel_sel0(self) -> DBIAS_CHANNEL_SEL0 {
        unsafe { <DBIAS_CHANNEL_SEL0>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel_sel1(self) -> DBIAS_CHANNEL_SEL1 {
        unsafe { <DBIAS_CHANNEL_SEL1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel0_sel(self) -> DBIAS_CHANNEL0_SEL {
        unsafe { <DBIAS_CHANNEL0_SEL>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel1_sel(self) -> DBIAS_CHANNEL1_SEL {
        unsafe { <DBIAS_CHANNEL1_SEL>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel2_sel(self) -> DBIAS_CHANNEL2_SEL {
        unsafe { <DBIAS_CHANNEL2_SEL>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel3_sel(self) -> DBIAS_CHANNEL3_SEL {
        unsafe { <DBIAS_CHANNEL3_SEL>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - needs desc"]
    #[inline(always)]
    pub const fn dbias_channel4_sel(self) -> DBIAS_CHANNEL4_SEL {
        unsafe { <DBIAS_CHANNEL4_SEL>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - needs desc"]
    #[inline(always)]
    pub const fn dbias_cmd0(self) -> DBIAS_CMD0 {
        unsafe { <DBIAS_CMD0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - needs desc"]
    #[inline(always)]
    pub const fn dbias_cmd1(self) -> DBIAS_CMD1 {
        unsafe { <DBIAS_CMD1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - needs desc"]
    #[inline(always)]
    pub const fn dbias_cmd2(self) -> DBIAS_CMD2 {
        unsafe { <DBIAS_CMD2>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - needs desc"]
    #[inline(always)]
    pub const fn dbias_cmd3(self) -> DBIAS_CMD3 {
        unsafe { <DBIAS_CMD3>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - needs desc"]
    #[inline(always)]
    pub const fn dbias_cmd4(self) -> DBIAS_CMD4 {
        unsafe { <DBIAS_CMD4>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - needs desc"]
    #[inline(always)]
    pub const fn dbias_timer(self) -> DBIAS_TIMER {
        unsafe { <DBIAS_TIMER>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt0_conf1(self) -> COMB_PD_SITE0_UNIT0_VT0_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt0_conf1(self) -> COMB_PD_SITE0_UNIT1_VT0_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt0_conf1(self) -> COMB_PD_SITE0_UNIT2_VT0_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt0_conf1(self) -> COMB_PD_SITE0_UNIT3_VT0_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt1_conf1(self) -> COMB_PD_SITE0_UNIT0_VT1_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt1_conf1(self) -> COMB_PD_SITE0_UNIT1_VT1_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt1_conf1(self) -> COMB_PD_SITE0_UNIT2_VT1_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt1_conf1(self) -> COMB_PD_SITE0_UNIT3_VT1_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt2_conf1(self) -> COMB_PD_SITE0_UNIT0_VT2_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt2_conf1(self) -> COMB_PD_SITE0_UNIT1_VT2_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt2_conf1(self) -> COMB_PD_SITE0_UNIT2_VT2_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt2_conf1(self) -> COMB_PD_SITE0_UNIT3_VT2_CONF1 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt0_conf1(self) -> COMB_PD_SITE1_UNIT0_VT0_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt0_conf1(self) -> COMB_PD_SITE1_UNIT1_VT0_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt0_conf1(self) -> COMB_PD_SITE1_UNIT2_VT0_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt0_conf1(self) -> COMB_PD_SITE1_UNIT3_VT0_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt1_conf1(self) -> COMB_PD_SITE1_UNIT0_VT1_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt1_conf1(self) -> COMB_PD_SITE1_UNIT1_VT1_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt1_conf1(self) -> COMB_PD_SITE1_UNIT2_VT1_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt1_conf1(self) -> COMB_PD_SITE1_UNIT3_VT1_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt2_conf1(self) -> COMB_PD_SITE1_UNIT0_VT2_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt2_conf1(self) -> COMB_PD_SITE1_UNIT1_VT2_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt2_conf1(self) -> COMB_PD_SITE1_UNIT2_VT2_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt2_conf1(self) -> COMB_PD_SITE1_UNIT3_VT2_CONF1 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt0_conf1(self) -> COMB_PD_SITE2_UNIT0_VT0_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt0_conf1(self) -> COMB_PD_SITE2_UNIT1_VT0_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt0_conf1(self) -> COMB_PD_SITE2_UNIT2_VT0_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt0_conf1(self) -> COMB_PD_SITE2_UNIT3_VT0_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt1_conf1(self) -> COMB_PD_SITE2_UNIT0_VT1_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt1_conf1(self) -> COMB_PD_SITE2_UNIT1_VT1_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt1_conf1(self) -> COMB_PD_SITE2_UNIT2_VT1_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt1_conf1(self) -> COMB_PD_SITE2_UNIT3_VT1_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt2_conf1(self) -> COMB_PD_SITE2_UNIT0_VT2_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt2_conf1(self) -> COMB_PD_SITE2_UNIT1_VT2_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt2_conf1(self) -> COMB_PD_SITE2_UNIT2_VT2_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt2_conf1(self) -> COMB_PD_SITE2_UNIT3_VT2_CONF1 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt0_conf1(self) -> COMB_PD_SITE3_UNIT0_VT0_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt0_conf1(self) -> COMB_PD_SITE3_UNIT1_VT0_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt0_conf1(self) -> COMB_PD_SITE3_UNIT2_VT0_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt0_conf1(self) -> COMB_PD_SITE3_UNIT3_VT0_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT0_CONF1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt1_conf1(self) -> COMB_PD_SITE3_UNIT0_VT1_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt1_conf1(self) -> COMB_PD_SITE3_UNIT1_VT1_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt1_conf1(self) -> COMB_PD_SITE3_UNIT2_VT1_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt1_conf1(self) -> COMB_PD_SITE3_UNIT3_VT1_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT1_CONF1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt2_conf1(self) -> COMB_PD_SITE3_UNIT0_VT2_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt2_conf1(self) -> COMB_PD_SITE3_UNIT1_VT2_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt2_conf1(self) -> COMB_PD_SITE3_UNIT2_VT2_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt2_conf1(self) -> COMB_PD_SITE3_UNIT3_VT2_CONF1 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT2_CONF1>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt0_conf2(self) -> COMB_PD_SITE0_UNIT0_VT0_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt0_conf2(self) -> COMB_PD_SITE0_UNIT1_VT0_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt0_conf2(self) -> COMB_PD_SITE0_UNIT2_VT0_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt0_conf2(self) -> COMB_PD_SITE0_UNIT3_VT0_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt1_conf2(self) -> COMB_PD_SITE0_UNIT0_VT1_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt1_conf2(self) -> COMB_PD_SITE0_UNIT1_VT1_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt1_conf2(self) -> COMB_PD_SITE0_UNIT2_VT1_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt1_conf2(self) -> COMB_PD_SITE0_UNIT3_VT1_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit0_vt2_conf2(self) -> COMB_PD_SITE0_UNIT0_VT2_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT0_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit1_vt2_conf2(self) -> COMB_PD_SITE0_UNIT1_VT2_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT1_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit2_vt2_conf2(self) -> COMB_PD_SITE0_UNIT2_VT2_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT2_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site0_unit3_vt2_conf2(self) -> COMB_PD_SITE0_UNIT3_VT2_CONF2 {
        unsafe { <COMB_PD_SITE0_UNIT3_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt0_conf2(self) -> COMB_PD_SITE1_UNIT0_VT0_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt0_conf2(self) -> COMB_PD_SITE1_UNIT1_VT0_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt0_conf2(self) -> COMB_PD_SITE1_UNIT2_VT0_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt0_conf2(self) -> COMB_PD_SITE1_UNIT3_VT0_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt1_conf2(self) -> COMB_PD_SITE1_UNIT0_VT1_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt1_conf2(self) -> COMB_PD_SITE1_UNIT1_VT1_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt1_conf2(self) -> COMB_PD_SITE1_UNIT2_VT1_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt1_conf2(self) -> COMB_PD_SITE1_UNIT3_VT1_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit0_vt2_conf2(self) -> COMB_PD_SITE1_UNIT0_VT2_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT0_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit1_vt2_conf2(self) -> COMB_PD_SITE1_UNIT1_VT2_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT1_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit2_vt2_conf2(self) -> COMB_PD_SITE1_UNIT2_VT2_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT2_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site1_unit3_vt2_conf2(self) -> COMB_PD_SITE1_UNIT3_VT2_CONF2 {
        unsafe { <COMB_PD_SITE1_UNIT3_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt0_conf2(self) -> COMB_PD_SITE2_UNIT0_VT0_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt0_conf2(self) -> COMB_PD_SITE2_UNIT1_VT0_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt0_conf2(self) -> COMB_PD_SITE2_UNIT2_VT0_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt0_conf2(self) -> COMB_PD_SITE2_UNIT3_VT0_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt1_conf2(self) -> COMB_PD_SITE2_UNIT0_VT1_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt1_conf2(self) -> COMB_PD_SITE2_UNIT1_VT1_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt1_conf2(self) -> COMB_PD_SITE2_UNIT2_VT1_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt1_conf2(self) -> COMB_PD_SITE2_UNIT3_VT1_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit0_vt2_conf2(self) -> COMB_PD_SITE2_UNIT0_VT2_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT0_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit1_vt2_conf2(self) -> COMB_PD_SITE2_UNIT1_VT2_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT1_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit2_vt2_conf2(self) -> COMB_PD_SITE2_UNIT2_VT2_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT2_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site2_unit3_vt2_conf2(self) -> COMB_PD_SITE2_UNIT3_VT2_CONF2 {
        unsafe { <COMB_PD_SITE2_UNIT3_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt0_conf2(self) -> COMB_PD_SITE3_UNIT0_VT0_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt0_conf2(self) -> COMB_PD_SITE3_UNIT1_VT0_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt0_conf2(self) -> COMB_PD_SITE3_UNIT2_VT0_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt0_conf2(self) -> COMB_PD_SITE3_UNIT3_VT0_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT0_CONF2>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt1_conf2(self) -> COMB_PD_SITE3_UNIT0_VT1_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt1_conf2(self) -> COMB_PD_SITE3_UNIT1_VT1_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt1_conf2(self) -> COMB_PD_SITE3_UNIT2_VT1_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt1_conf2(self) -> COMB_PD_SITE3_UNIT3_VT1_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT1_CONF2>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit0_vt2_conf2(self) -> COMB_PD_SITE3_UNIT0_VT2_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT0_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit1_vt2_conf2(self) -> COMB_PD_SITE3_UNIT1_VT2_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT1_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit2_vt2_conf2(self) -> COMB_PD_SITE3_UNIT2_VT2_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT2_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - needs desc"]
    #[inline(always)]
    pub const fn comb_pd_site3_unit3_vt2_conf2(self) -> COMB_PD_SITE3_UNIT3_VT2_CONF2 {
        unsafe { <COMB_PD_SITE3_UNIT3_VT2_CONF2>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - needs field desc"]
    #[inline(always)]
    pub const fn value_update(self) -> VALUE_UPDATE {
        unsafe { <VALUE_UPDATE>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - needs field desc"]
    #[inline(always)]
    pub const fn bypass_chain(self) -> BYPASS_CHAIN {
        unsafe { <BYPASS_CHAIN>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec0(self) -> DLY_NUM_REC0 {
        unsafe { <DLY_NUM_REC0>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec1(self) -> DLY_NUM_REC1 {
        unsafe { <DLY_NUM_REC1>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec2(self) -> DLY_NUM_REC2 {
        unsafe { <DLY_NUM_REC2>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec3(self) -> DLY_NUM_REC3 {
        unsafe { <DLY_NUM_REC3>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec4(self) -> DLY_NUM_REC4 {
        unsafe { <DLY_NUM_REC4>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec5(self) -> DLY_NUM_REC5 {
        unsafe { <DLY_NUM_REC5>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec6(self) -> DLY_NUM_REC6 {
        unsafe { <DLY_NUM_REC6>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec7(self) -> DLY_NUM_REC7 {
        unsafe { <DLY_NUM_REC7>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_rec_clr(self) -> DLY_NUM_REC_CLR {
        unsafe { <DLY_NUM_REC_CLR>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - needs field desc"]
    #[inline(always)]
    pub const fn dly_num_dump_conf(self) -> DLY_NUM_DUMP_CONF {
        unsafe { <DLY_NUM_DUMP_CONF>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - needs field desc"]
    #[inline(always)]
    pub const fn pwr_glitch_conf(self) -> PWR_GLITCH_CONF {
        unsafe { <PWR_GLITCH_CONF>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - needs field desc"]
    #[inline(always)]
    pub const fn dbias_active_time(self) -> DBIAS_ACTIVE_TIME {
        unsafe { <DBIAS_ACTIVE_TIME>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - needs field desc"]
    #[inline(always)]
    pub const fn dbias_idle_time(self) -> DBIAS_IDLE_TIME {
        unsafe { <DBIAS_IDLE_TIME>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0xffc - version register"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(4092).cast()) }
    }
}
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_high0::R), [`W`](pmup_bitmap_high0::W)."]
pub type PMUP_BITMAP_HIGH0 = crate::Reg<pmup_bitmap_high0::PMUP_BITMAP_HIGH0_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_high0;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_high1::R), [`W`](pmup_bitmap_high1::W)."]
pub type PMUP_BITMAP_HIGH1 = crate::Reg<pmup_bitmap_high1::PMUP_BITMAP_HIGH1_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_high1;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_high2::R), [`W`](pmup_bitmap_high2::W)."]
pub type PMUP_BITMAP_HIGH2 = crate::Reg<pmup_bitmap_high2::PMUP_BITMAP_HIGH2_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_high2;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_high3::R), [`W`](pmup_bitmap_high3::W)."]
pub type PMUP_BITMAP_HIGH3 = crate::Reg<pmup_bitmap_high3::PMUP_BITMAP_HIGH3_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_high3;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_high4::R), [`W`](pmup_bitmap_high4::W)."]
pub type PMUP_BITMAP_HIGH4 = crate::Reg<pmup_bitmap_high4::PMUP_BITMAP_HIGH4_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_high4;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_low0::R), [`W`](pmup_bitmap_low0::W)."]
pub type PMUP_BITMAP_LOW0 = crate::Reg<pmup_bitmap_low0::PMUP_BITMAP_LOW0_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_low0;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_low1::R), [`W`](pmup_bitmap_low1::W)."]
pub type PMUP_BITMAP_LOW1 = crate::Reg<pmup_bitmap_low1::PMUP_BITMAP_LOW1_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_low1;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_low2::R), [`W`](pmup_bitmap_low2::W)."]
pub type PMUP_BITMAP_LOW2 = crate::Reg<pmup_bitmap_low2::PMUP_BITMAP_LOW2_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_low2;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_low3::R), [`W`](pmup_bitmap_low3::W)."]
pub type PMUP_BITMAP_LOW3 = crate::Reg<pmup_bitmap_low3::PMUP_BITMAP_LOW3_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_low3;
#[doc = "select valid pvt channel\n\nRead-write, reset value `0`. Fields: [`R`](pmup_bitmap_low4::R), [`W`](pmup_bitmap_low4::W)."]
pub type PMUP_BITMAP_LOW4 = crate::Reg<pmup_bitmap_low4::PMUP_BITMAP_LOW4_SPEC>;
#[doc = "select valid pvt channel"]
pub mod pmup_bitmap_low4;
#[doc = "configure pump drv\n\nRead-write, reset value `0x0100`. Fields: [`R`](pmup_drv_cfg::R), [`W`](pmup_drv_cfg::W)."]
pub type PMUP_DRV_CFG = crate::Reg<pmup_drv_cfg::PMUP_DRV_CFG_SPEC>;
#[doc = "configure pump drv"]
pub mod pmup_drv_cfg;
#[doc = "configure the code of valid pump channel code\n\nRead-write, reset value `0`. Fields: [`R`](pmup_channel_cfg::R), [`W`](pmup_channel_cfg::W)."]
pub type PMUP_CHANNEL_CFG = crate::Reg<pmup_channel_cfg::PMUP_CHANNEL_CFG_SPEC>;
#[doc = "configure the code of valid pump channel code"]
pub mod pmup_channel_cfg;
#[doc = "configure pvt clk\n\nRead-write, reset value `0`. Fields: [`R`](clk_cfg::R), [`W`](clk_cfg::W)."]
pub type CLK_CFG = crate::Reg<clk_cfg::CLK_CFG_SPEC>;
#[doc = "configure pvt clk"]
pub mod clk_cfg;
#[doc = "needs desc\n\nRead-write, reset value `0x8102_0400`. Fields: [`R`](dbias_channel_sel0::R), [`W`](dbias_channel_sel0::W)."]
pub type DBIAS_CHANNEL_SEL0 = crate::Reg<dbias_channel_sel0::DBIAS_CHANNEL_SEL0_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel_sel0;
#[doc = "needs desc\n\nRead-write, reset value `0x8000_0000`. Fields: [`R`](dbias_channel_sel1::R), [`W`](dbias_channel_sel1::W)."]
pub type DBIAS_CHANNEL_SEL1 = crate::Reg<dbias_channel_sel1::DBIAS_CHANNEL_SEL1_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel_sel1;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_channel0_sel::R), [`W`](dbias_channel0_sel::W)."]
pub type DBIAS_CHANNEL0_SEL = crate::Reg<dbias_channel0_sel::DBIAS_CHANNEL0_SEL_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel0_sel;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_channel1_sel::R), [`W`](dbias_channel1_sel::W)."]
pub type DBIAS_CHANNEL1_SEL = crate::Reg<dbias_channel1_sel::DBIAS_CHANNEL1_SEL_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel1_sel;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_channel2_sel::R), [`W`](dbias_channel2_sel::W)."]
pub type DBIAS_CHANNEL2_SEL = crate::Reg<dbias_channel2_sel::DBIAS_CHANNEL2_SEL_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel2_sel;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_channel3_sel::R), [`W`](dbias_channel3_sel::W)."]
pub type DBIAS_CHANNEL3_SEL = crate::Reg<dbias_channel3_sel::DBIAS_CHANNEL3_SEL_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel3_sel;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_channel4_sel::R), [`W`](dbias_channel4_sel::W)."]
pub type DBIAS_CHANNEL4_SEL = crate::Reg<dbias_channel4_sel::DBIAS_CHANNEL4_SEL_SPEC>;
#[doc = "needs desc"]
pub mod dbias_channel4_sel;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_cmd0::R), [`W`](dbias_cmd0::W)."]
pub type DBIAS_CMD0 = crate::Reg<dbias_cmd0::DBIAS_CMD0_SPEC>;
#[doc = "needs desc"]
pub mod dbias_cmd0;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_cmd1::R), [`W`](dbias_cmd1::W)."]
pub type DBIAS_CMD1 = crate::Reg<dbias_cmd1::DBIAS_CMD1_SPEC>;
#[doc = "needs desc"]
pub mod dbias_cmd1;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_cmd2::R), [`W`](dbias_cmd2::W)."]
pub type DBIAS_CMD2 = crate::Reg<dbias_cmd2::DBIAS_CMD2_SPEC>;
#[doc = "needs desc"]
pub mod dbias_cmd2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_cmd3::R), [`W`](dbias_cmd3::W)."]
pub type DBIAS_CMD3 = crate::Reg<dbias_cmd3::DBIAS_CMD3_SPEC>;
#[doc = "needs desc"]
pub mod dbias_cmd3;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](dbias_cmd4::R), [`W`](dbias_cmd4::W)."]
pub type DBIAS_CMD4 = crate::Reg<dbias_cmd4::DBIAS_CMD4_SPEC>;
#[doc = "needs desc"]
pub mod dbias_cmd4;
#[doc = "needs desc\n\nRead-write, reset value `0x7fff_a000`. Fields: [`R`](dbias_timer::R), [`W`](dbias_timer::W)."]
pub type DBIAS_TIMER = crate::Reg<dbias_timer::DBIAS_TIMER_SPEC>;
#[doc = "needs desc"]
pub mod dbias_timer;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit0_vt0_conf1::R), [`W`](comb_pd_site0_unit0_vt0_conf1::W)."]
pub type COMB_PD_SITE0_UNIT0_VT0_CONF1 =
    crate::Reg<comb_pd_site0_unit0_vt0_conf1::COMB_PD_SITE0_UNIT0_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit1_vt0_conf1::R), [`W`](comb_pd_site0_unit1_vt0_conf1::W)."]
pub type COMB_PD_SITE0_UNIT1_VT0_CONF1 =
    crate::Reg<comb_pd_site0_unit1_vt0_conf1::COMB_PD_SITE0_UNIT1_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit2_vt0_conf1::R), [`W`](comb_pd_site0_unit2_vt0_conf1::W)."]
pub type COMB_PD_SITE0_UNIT2_VT0_CONF1 =
    crate::Reg<comb_pd_site0_unit2_vt0_conf1::COMB_PD_SITE0_UNIT2_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit3_vt0_conf1::R), [`W`](comb_pd_site0_unit3_vt0_conf1::W)."]
pub type COMB_PD_SITE0_UNIT3_VT0_CONF1 =
    crate::Reg<comb_pd_site0_unit3_vt0_conf1::COMB_PD_SITE0_UNIT3_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit0_vt1_conf1::R), [`W`](comb_pd_site0_unit0_vt1_conf1::W)."]
pub type COMB_PD_SITE0_UNIT0_VT1_CONF1 =
    crate::Reg<comb_pd_site0_unit0_vt1_conf1::COMB_PD_SITE0_UNIT0_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit1_vt1_conf1::R), [`W`](comb_pd_site0_unit1_vt1_conf1::W)."]
pub type COMB_PD_SITE0_UNIT1_VT1_CONF1 =
    crate::Reg<comb_pd_site0_unit1_vt1_conf1::COMB_PD_SITE0_UNIT1_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit2_vt1_conf1::R), [`W`](comb_pd_site0_unit2_vt1_conf1::W)."]
pub type COMB_PD_SITE0_UNIT2_VT1_CONF1 =
    crate::Reg<comb_pd_site0_unit2_vt1_conf1::COMB_PD_SITE0_UNIT2_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit3_vt1_conf1::R), [`W`](comb_pd_site0_unit3_vt1_conf1::W)."]
pub type COMB_PD_SITE0_UNIT3_VT1_CONF1 =
    crate::Reg<comb_pd_site0_unit3_vt1_conf1::COMB_PD_SITE0_UNIT3_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit0_vt2_conf1::R), [`W`](comb_pd_site0_unit0_vt2_conf1::W)."]
pub type COMB_PD_SITE0_UNIT0_VT2_CONF1 =
    crate::Reg<comb_pd_site0_unit0_vt2_conf1::COMB_PD_SITE0_UNIT0_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit1_vt2_conf1::R), [`W`](comb_pd_site0_unit1_vt2_conf1::W)."]
pub type COMB_PD_SITE0_UNIT1_VT2_CONF1 =
    crate::Reg<comb_pd_site0_unit1_vt2_conf1::COMB_PD_SITE0_UNIT1_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit2_vt2_conf1::R), [`W`](comb_pd_site0_unit2_vt2_conf1::W)."]
pub type COMB_PD_SITE0_UNIT2_VT2_CONF1 =
    crate::Reg<comb_pd_site0_unit2_vt2_conf1::COMB_PD_SITE0_UNIT2_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site0_unit3_vt2_conf1::R), [`W`](comb_pd_site0_unit3_vt2_conf1::W)."]
pub type COMB_PD_SITE0_UNIT3_VT2_CONF1 =
    crate::Reg<comb_pd_site0_unit3_vt2_conf1::COMB_PD_SITE0_UNIT3_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit0_vt0_conf1::R), [`W`](comb_pd_site1_unit0_vt0_conf1::W)."]
pub type COMB_PD_SITE1_UNIT0_VT0_CONF1 =
    crate::Reg<comb_pd_site1_unit0_vt0_conf1::COMB_PD_SITE1_UNIT0_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit1_vt0_conf1::R), [`W`](comb_pd_site1_unit1_vt0_conf1::W)."]
pub type COMB_PD_SITE1_UNIT1_VT0_CONF1 =
    crate::Reg<comb_pd_site1_unit1_vt0_conf1::COMB_PD_SITE1_UNIT1_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit2_vt0_conf1::R), [`W`](comb_pd_site1_unit2_vt0_conf1::W)."]
pub type COMB_PD_SITE1_UNIT2_VT0_CONF1 =
    crate::Reg<comb_pd_site1_unit2_vt0_conf1::COMB_PD_SITE1_UNIT2_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit3_vt0_conf1::R), [`W`](comb_pd_site1_unit3_vt0_conf1::W)."]
pub type COMB_PD_SITE1_UNIT3_VT0_CONF1 =
    crate::Reg<comb_pd_site1_unit3_vt0_conf1::COMB_PD_SITE1_UNIT3_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit0_vt1_conf1::R), [`W`](comb_pd_site1_unit0_vt1_conf1::W)."]
pub type COMB_PD_SITE1_UNIT0_VT1_CONF1 =
    crate::Reg<comb_pd_site1_unit0_vt1_conf1::COMB_PD_SITE1_UNIT0_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit1_vt1_conf1::R), [`W`](comb_pd_site1_unit1_vt1_conf1::W)."]
pub type COMB_PD_SITE1_UNIT1_VT1_CONF1 =
    crate::Reg<comb_pd_site1_unit1_vt1_conf1::COMB_PD_SITE1_UNIT1_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit2_vt1_conf1::R), [`W`](comb_pd_site1_unit2_vt1_conf1::W)."]
pub type COMB_PD_SITE1_UNIT2_VT1_CONF1 =
    crate::Reg<comb_pd_site1_unit2_vt1_conf1::COMB_PD_SITE1_UNIT2_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit3_vt1_conf1::R), [`W`](comb_pd_site1_unit3_vt1_conf1::W)."]
pub type COMB_PD_SITE1_UNIT3_VT1_CONF1 =
    crate::Reg<comb_pd_site1_unit3_vt1_conf1::COMB_PD_SITE1_UNIT3_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit0_vt2_conf1::R), [`W`](comb_pd_site1_unit0_vt2_conf1::W)."]
pub type COMB_PD_SITE1_UNIT0_VT2_CONF1 =
    crate::Reg<comb_pd_site1_unit0_vt2_conf1::COMB_PD_SITE1_UNIT0_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit1_vt2_conf1::R), [`W`](comb_pd_site1_unit1_vt2_conf1::W)."]
pub type COMB_PD_SITE1_UNIT1_VT2_CONF1 =
    crate::Reg<comb_pd_site1_unit1_vt2_conf1::COMB_PD_SITE1_UNIT1_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit2_vt2_conf1::R), [`W`](comb_pd_site1_unit2_vt2_conf1::W)."]
pub type COMB_PD_SITE1_UNIT2_VT2_CONF1 =
    crate::Reg<comb_pd_site1_unit2_vt2_conf1::COMB_PD_SITE1_UNIT2_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site1_unit3_vt2_conf1::R), [`W`](comb_pd_site1_unit3_vt2_conf1::W)."]
pub type COMB_PD_SITE1_UNIT3_VT2_CONF1 =
    crate::Reg<comb_pd_site1_unit3_vt2_conf1::COMB_PD_SITE1_UNIT3_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit0_vt0_conf1::R), [`W`](comb_pd_site2_unit0_vt0_conf1::W)."]
pub type COMB_PD_SITE2_UNIT0_VT0_CONF1 =
    crate::Reg<comb_pd_site2_unit0_vt0_conf1::COMB_PD_SITE2_UNIT0_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit1_vt0_conf1::R), [`W`](comb_pd_site2_unit1_vt0_conf1::W)."]
pub type COMB_PD_SITE2_UNIT1_VT0_CONF1 =
    crate::Reg<comb_pd_site2_unit1_vt0_conf1::COMB_PD_SITE2_UNIT1_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit2_vt0_conf1::R), [`W`](comb_pd_site2_unit2_vt0_conf1::W)."]
pub type COMB_PD_SITE2_UNIT2_VT0_CONF1 =
    crate::Reg<comb_pd_site2_unit2_vt0_conf1::COMB_PD_SITE2_UNIT2_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit3_vt0_conf1::R), [`W`](comb_pd_site2_unit3_vt0_conf1::W)."]
pub type COMB_PD_SITE2_UNIT3_VT0_CONF1 =
    crate::Reg<comb_pd_site2_unit3_vt0_conf1::COMB_PD_SITE2_UNIT3_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit0_vt1_conf1::R), [`W`](comb_pd_site2_unit0_vt1_conf1::W)."]
pub type COMB_PD_SITE2_UNIT0_VT1_CONF1 =
    crate::Reg<comb_pd_site2_unit0_vt1_conf1::COMB_PD_SITE2_UNIT0_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit1_vt1_conf1::R), [`W`](comb_pd_site2_unit1_vt1_conf1::W)."]
pub type COMB_PD_SITE2_UNIT1_VT1_CONF1 =
    crate::Reg<comb_pd_site2_unit1_vt1_conf1::COMB_PD_SITE2_UNIT1_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit2_vt1_conf1::R), [`W`](comb_pd_site2_unit2_vt1_conf1::W)."]
pub type COMB_PD_SITE2_UNIT2_VT1_CONF1 =
    crate::Reg<comb_pd_site2_unit2_vt1_conf1::COMB_PD_SITE2_UNIT2_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit3_vt1_conf1::R), [`W`](comb_pd_site2_unit3_vt1_conf1::W)."]
pub type COMB_PD_SITE2_UNIT3_VT1_CONF1 =
    crate::Reg<comb_pd_site2_unit3_vt1_conf1::COMB_PD_SITE2_UNIT3_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit0_vt2_conf1::R), [`W`](comb_pd_site2_unit0_vt2_conf1::W)."]
pub type COMB_PD_SITE2_UNIT0_VT2_CONF1 =
    crate::Reg<comb_pd_site2_unit0_vt2_conf1::COMB_PD_SITE2_UNIT0_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit1_vt2_conf1::R), [`W`](comb_pd_site2_unit1_vt2_conf1::W)."]
pub type COMB_PD_SITE2_UNIT1_VT2_CONF1 =
    crate::Reg<comb_pd_site2_unit1_vt2_conf1::COMB_PD_SITE2_UNIT1_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit2_vt2_conf1::R), [`W`](comb_pd_site2_unit2_vt2_conf1::W)."]
pub type COMB_PD_SITE2_UNIT2_VT2_CONF1 =
    crate::Reg<comb_pd_site2_unit2_vt2_conf1::COMB_PD_SITE2_UNIT2_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site2_unit3_vt2_conf1::R), [`W`](comb_pd_site2_unit3_vt2_conf1::W)."]
pub type COMB_PD_SITE2_UNIT3_VT2_CONF1 =
    crate::Reg<comb_pd_site2_unit3_vt2_conf1::COMB_PD_SITE2_UNIT3_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit0_vt0_conf1::R), [`W`](comb_pd_site3_unit0_vt0_conf1::W)."]
pub type COMB_PD_SITE3_UNIT0_VT0_CONF1 =
    crate::Reg<comb_pd_site3_unit0_vt0_conf1::COMB_PD_SITE3_UNIT0_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit1_vt0_conf1::R), [`W`](comb_pd_site3_unit1_vt0_conf1::W)."]
pub type COMB_PD_SITE3_UNIT1_VT0_CONF1 =
    crate::Reg<comb_pd_site3_unit1_vt0_conf1::COMB_PD_SITE3_UNIT1_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit2_vt0_conf1::R), [`W`](comb_pd_site3_unit2_vt0_conf1::W)."]
pub type COMB_PD_SITE3_UNIT2_VT0_CONF1 =
    crate::Reg<comb_pd_site3_unit2_vt0_conf1::COMB_PD_SITE3_UNIT2_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit3_vt0_conf1::R), [`W`](comb_pd_site3_unit3_vt0_conf1::W)."]
pub type COMB_PD_SITE3_UNIT3_VT0_CONF1 =
    crate::Reg<comb_pd_site3_unit3_vt0_conf1::COMB_PD_SITE3_UNIT3_VT0_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt0_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit0_vt1_conf1::R), [`W`](comb_pd_site3_unit0_vt1_conf1::W)."]
pub type COMB_PD_SITE3_UNIT0_VT1_CONF1 =
    crate::Reg<comb_pd_site3_unit0_vt1_conf1::COMB_PD_SITE3_UNIT0_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit1_vt1_conf1::R), [`W`](comb_pd_site3_unit1_vt1_conf1::W)."]
pub type COMB_PD_SITE3_UNIT1_VT1_CONF1 =
    crate::Reg<comb_pd_site3_unit1_vt1_conf1::COMB_PD_SITE3_UNIT1_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit2_vt1_conf1::R), [`W`](comb_pd_site3_unit2_vt1_conf1::W)."]
pub type COMB_PD_SITE3_UNIT2_VT1_CONF1 =
    crate::Reg<comb_pd_site3_unit2_vt1_conf1::COMB_PD_SITE3_UNIT2_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit3_vt1_conf1::R), [`W`](comb_pd_site3_unit3_vt1_conf1::W)."]
pub type COMB_PD_SITE3_UNIT3_VT1_CONF1 =
    crate::Reg<comb_pd_site3_unit3_vt1_conf1::COMB_PD_SITE3_UNIT3_VT1_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt1_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit0_vt2_conf1::R), [`W`](comb_pd_site3_unit0_vt2_conf1::W)."]
pub type COMB_PD_SITE3_UNIT0_VT2_CONF1 =
    crate::Reg<comb_pd_site3_unit0_vt2_conf1::COMB_PD_SITE3_UNIT0_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit1_vt2_conf1::R), [`W`](comb_pd_site3_unit1_vt2_conf1::W)."]
pub type COMB_PD_SITE3_UNIT1_VT2_CONF1 =
    crate::Reg<comb_pd_site3_unit1_vt2_conf1::COMB_PD_SITE3_UNIT1_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit2_vt2_conf1::R), [`W`](comb_pd_site3_unit2_vt2_conf1::W)."]
pub type COMB_PD_SITE3_UNIT2_VT2_CONF1 =
    crate::Reg<comb_pd_site3_unit2_vt2_conf1::COMB_PD_SITE3_UNIT2_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0x50`. Fields: [`R`](comb_pd_site3_unit3_vt2_conf1::R), [`W`](comb_pd_site3_unit3_vt2_conf1::W)."]
pub type COMB_PD_SITE3_UNIT3_VT2_CONF1 =
    crate::Reg<comb_pd_site3_unit3_vt2_conf1::COMB_PD_SITE3_UNIT3_VT2_CONF1_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt2_conf1;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit0_vt0_conf2::R), [`W`](comb_pd_site0_unit0_vt0_conf2::W)."]
pub type COMB_PD_SITE0_UNIT0_VT0_CONF2 =
    crate::Reg<comb_pd_site0_unit0_vt0_conf2::COMB_PD_SITE0_UNIT0_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit1_vt0_conf2::R), [`W`](comb_pd_site0_unit1_vt0_conf2::W)."]
pub type COMB_PD_SITE0_UNIT1_VT0_CONF2 =
    crate::Reg<comb_pd_site0_unit1_vt0_conf2::COMB_PD_SITE0_UNIT1_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit2_vt0_conf2::R), [`W`](comb_pd_site0_unit2_vt0_conf2::W)."]
pub type COMB_PD_SITE0_UNIT2_VT0_CONF2 =
    crate::Reg<comb_pd_site0_unit2_vt0_conf2::COMB_PD_SITE0_UNIT2_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit3_vt0_conf2::R), [`W`](comb_pd_site0_unit3_vt0_conf2::W)."]
pub type COMB_PD_SITE0_UNIT3_VT0_CONF2 =
    crate::Reg<comb_pd_site0_unit3_vt0_conf2::COMB_PD_SITE0_UNIT3_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit0_vt1_conf2::R), [`W`](comb_pd_site0_unit0_vt1_conf2::W)."]
pub type COMB_PD_SITE0_UNIT0_VT1_CONF2 =
    crate::Reg<comb_pd_site0_unit0_vt1_conf2::COMB_PD_SITE0_UNIT0_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit1_vt1_conf2::R), [`W`](comb_pd_site0_unit1_vt1_conf2::W)."]
pub type COMB_PD_SITE0_UNIT1_VT1_CONF2 =
    crate::Reg<comb_pd_site0_unit1_vt1_conf2::COMB_PD_SITE0_UNIT1_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit2_vt1_conf2::R), [`W`](comb_pd_site0_unit2_vt1_conf2::W)."]
pub type COMB_PD_SITE0_UNIT2_VT1_CONF2 =
    crate::Reg<comb_pd_site0_unit2_vt1_conf2::COMB_PD_SITE0_UNIT2_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit3_vt1_conf2::R), [`W`](comb_pd_site0_unit3_vt1_conf2::W)."]
pub type COMB_PD_SITE0_UNIT3_VT1_CONF2 =
    crate::Reg<comb_pd_site0_unit3_vt1_conf2::COMB_PD_SITE0_UNIT3_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit0_vt2_conf2::R), [`W`](comb_pd_site0_unit0_vt2_conf2::W)."]
pub type COMB_PD_SITE0_UNIT0_VT2_CONF2 =
    crate::Reg<comb_pd_site0_unit0_vt2_conf2::COMB_PD_SITE0_UNIT0_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit0_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit1_vt2_conf2::R), [`W`](comb_pd_site0_unit1_vt2_conf2::W)."]
pub type COMB_PD_SITE0_UNIT1_VT2_CONF2 =
    crate::Reg<comb_pd_site0_unit1_vt2_conf2::COMB_PD_SITE0_UNIT1_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit1_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit2_vt2_conf2::R), [`W`](comb_pd_site0_unit2_vt2_conf2::W)."]
pub type COMB_PD_SITE0_UNIT2_VT2_CONF2 =
    crate::Reg<comb_pd_site0_unit2_vt2_conf2::COMB_PD_SITE0_UNIT2_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit2_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site0_unit3_vt2_conf2::R), [`W`](comb_pd_site0_unit3_vt2_conf2::W)."]
pub type COMB_PD_SITE0_UNIT3_VT2_CONF2 =
    crate::Reg<comb_pd_site0_unit3_vt2_conf2::COMB_PD_SITE0_UNIT3_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site0_unit3_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit0_vt0_conf2::R), [`W`](comb_pd_site1_unit0_vt0_conf2::W)."]
pub type COMB_PD_SITE1_UNIT0_VT0_CONF2 =
    crate::Reg<comb_pd_site1_unit0_vt0_conf2::COMB_PD_SITE1_UNIT0_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit1_vt0_conf2::R), [`W`](comb_pd_site1_unit1_vt0_conf2::W)."]
pub type COMB_PD_SITE1_UNIT1_VT0_CONF2 =
    crate::Reg<comb_pd_site1_unit1_vt0_conf2::COMB_PD_SITE1_UNIT1_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit2_vt0_conf2::R), [`W`](comb_pd_site1_unit2_vt0_conf2::W)."]
pub type COMB_PD_SITE1_UNIT2_VT0_CONF2 =
    crate::Reg<comb_pd_site1_unit2_vt0_conf2::COMB_PD_SITE1_UNIT2_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit3_vt0_conf2::R), [`W`](comb_pd_site1_unit3_vt0_conf2::W)."]
pub type COMB_PD_SITE1_UNIT3_VT0_CONF2 =
    crate::Reg<comb_pd_site1_unit3_vt0_conf2::COMB_PD_SITE1_UNIT3_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit0_vt1_conf2::R), [`W`](comb_pd_site1_unit0_vt1_conf2::W)."]
pub type COMB_PD_SITE1_UNIT0_VT1_CONF2 =
    crate::Reg<comb_pd_site1_unit0_vt1_conf2::COMB_PD_SITE1_UNIT0_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit1_vt1_conf2::R), [`W`](comb_pd_site1_unit1_vt1_conf2::W)."]
pub type COMB_PD_SITE1_UNIT1_VT1_CONF2 =
    crate::Reg<comb_pd_site1_unit1_vt1_conf2::COMB_PD_SITE1_UNIT1_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit2_vt1_conf2::R), [`W`](comb_pd_site1_unit2_vt1_conf2::W)."]
pub type COMB_PD_SITE1_UNIT2_VT1_CONF2 =
    crate::Reg<comb_pd_site1_unit2_vt1_conf2::COMB_PD_SITE1_UNIT2_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit3_vt1_conf2::R), [`W`](comb_pd_site1_unit3_vt1_conf2::W)."]
pub type COMB_PD_SITE1_UNIT3_VT1_CONF2 =
    crate::Reg<comb_pd_site1_unit3_vt1_conf2::COMB_PD_SITE1_UNIT3_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit0_vt2_conf2::R), [`W`](comb_pd_site1_unit0_vt2_conf2::W)."]
pub type COMB_PD_SITE1_UNIT0_VT2_CONF2 =
    crate::Reg<comb_pd_site1_unit0_vt2_conf2::COMB_PD_SITE1_UNIT0_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit0_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit1_vt2_conf2::R), [`W`](comb_pd_site1_unit1_vt2_conf2::W)."]
pub type COMB_PD_SITE1_UNIT1_VT2_CONF2 =
    crate::Reg<comb_pd_site1_unit1_vt2_conf2::COMB_PD_SITE1_UNIT1_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit1_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit2_vt2_conf2::R), [`W`](comb_pd_site1_unit2_vt2_conf2::W)."]
pub type COMB_PD_SITE1_UNIT2_VT2_CONF2 =
    crate::Reg<comb_pd_site1_unit2_vt2_conf2::COMB_PD_SITE1_UNIT2_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit2_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site1_unit3_vt2_conf2::R), [`W`](comb_pd_site1_unit3_vt2_conf2::W)."]
pub type COMB_PD_SITE1_UNIT3_VT2_CONF2 =
    crate::Reg<comb_pd_site1_unit3_vt2_conf2::COMB_PD_SITE1_UNIT3_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site1_unit3_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit0_vt0_conf2::R), [`W`](comb_pd_site2_unit0_vt0_conf2::W)."]
pub type COMB_PD_SITE2_UNIT0_VT0_CONF2 =
    crate::Reg<comb_pd_site2_unit0_vt0_conf2::COMB_PD_SITE2_UNIT0_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit1_vt0_conf2::R), [`W`](comb_pd_site2_unit1_vt0_conf2::W)."]
pub type COMB_PD_SITE2_UNIT1_VT0_CONF2 =
    crate::Reg<comb_pd_site2_unit1_vt0_conf2::COMB_PD_SITE2_UNIT1_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit2_vt0_conf2::R), [`W`](comb_pd_site2_unit2_vt0_conf2::W)."]
pub type COMB_PD_SITE2_UNIT2_VT0_CONF2 =
    crate::Reg<comb_pd_site2_unit2_vt0_conf2::COMB_PD_SITE2_UNIT2_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit3_vt0_conf2::R), [`W`](comb_pd_site2_unit3_vt0_conf2::W)."]
pub type COMB_PD_SITE2_UNIT3_VT0_CONF2 =
    crate::Reg<comb_pd_site2_unit3_vt0_conf2::COMB_PD_SITE2_UNIT3_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit0_vt1_conf2::R), [`W`](comb_pd_site2_unit0_vt1_conf2::W)."]
pub type COMB_PD_SITE2_UNIT0_VT1_CONF2 =
    crate::Reg<comb_pd_site2_unit0_vt1_conf2::COMB_PD_SITE2_UNIT0_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit1_vt1_conf2::R), [`W`](comb_pd_site2_unit1_vt1_conf2::W)."]
pub type COMB_PD_SITE2_UNIT1_VT1_CONF2 =
    crate::Reg<comb_pd_site2_unit1_vt1_conf2::COMB_PD_SITE2_UNIT1_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit2_vt1_conf2::R), [`W`](comb_pd_site2_unit2_vt1_conf2::W)."]
pub type COMB_PD_SITE2_UNIT2_VT1_CONF2 =
    crate::Reg<comb_pd_site2_unit2_vt1_conf2::COMB_PD_SITE2_UNIT2_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit3_vt1_conf2::R), [`W`](comb_pd_site2_unit3_vt1_conf2::W)."]
pub type COMB_PD_SITE2_UNIT3_VT1_CONF2 =
    crate::Reg<comb_pd_site2_unit3_vt1_conf2::COMB_PD_SITE2_UNIT3_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit0_vt2_conf2::R), [`W`](comb_pd_site2_unit0_vt2_conf2::W)."]
pub type COMB_PD_SITE2_UNIT0_VT2_CONF2 =
    crate::Reg<comb_pd_site2_unit0_vt2_conf2::COMB_PD_SITE2_UNIT0_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit0_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit1_vt2_conf2::R), [`W`](comb_pd_site2_unit1_vt2_conf2::W)."]
pub type COMB_PD_SITE2_UNIT1_VT2_CONF2 =
    crate::Reg<comb_pd_site2_unit1_vt2_conf2::COMB_PD_SITE2_UNIT1_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit1_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit2_vt2_conf2::R), [`W`](comb_pd_site2_unit2_vt2_conf2::W)."]
pub type COMB_PD_SITE2_UNIT2_VT2_CONF2 =
    crate::Reg<comb_pd_site2_unit2_vt2_conf2::COMB_PD_SITE2_UNIT2_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit2_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site2_unit3_vt2_conf2::R), [`W`](comb_pd_site2_unit3_vt2_conf2::W)."]
pub type COMB_PD_SITE2_UNIT3_VT2_CONF2 =
    crate::Reg<comb_pd_site2_unit3_vt2_conf2::COMB_PD_SITE2_UNIT3_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site2_unit3_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit0_vt0_conf2::R), [`W`](comb_pd_site3_unit0_vt0_conf2::W)."]
pub type COMB_PD_SITE3_UNIT0_VT0_CONF2 =
    crate::Reg<comb_pd_site3_unit0_vt0_conf2::COMB_PD_SITE3_UNIT0_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit1_vt0_conf2::R), [`W`](comb_pd_site3_unit1_vt0_conf2::W)."]
pub type COMB_PD_SITE3_UNIT1_VT0_CONF2 =
    crate::Reg<comb_pd_site3_unit1_vt0_conf2::COMB_PD_SITE3_UNIT1_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit2_vt0_conf2::R), [`W`](comb_pd_site3_unit2_vt0_conf2::W)."]
pub type COMB_PD_SITE3_UNIT2_VT0_CONF2 =
    crate::Reg<comb_pd_site3_unit2_vt0_conf2::COMB_PD_SITE3_UNIT2_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit3_vt0_conf2::R), [`W`](comb_pd_site3_unit3_vt0_conf2::W)."]
pub type COMB_PD_SITE3_UNIT3_VT0_CONF2 =
    crate::Reg<comb_pd_site3_unit3_vt0_conf2::COMB_PD_SITE3_UNIT3_VT0_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt0_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit0_vt1_conf2::R), [`W`](comb_pd_site3_unit0_vt1_conf2::W)."]
pub type COMB_PD_SITE3_UNIT0_VT1_CONF2 =
    crate::Reg<comb_pd_site3_unit0_vt1_conf2::COMB_PD_SITE3_UNIT0_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit1_vt1_conf2::R), [`W`](comb_pd_site3_unit1_vt1_conf2::W)."]
pub type COMB_PD_SITE3_UNIT1_VT1_CONF2 =
    crate::Reg<comb_pd_site3_unit1_vt1_conf2::COMB_PD_SITE3_UNIT1_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit2_vt1_conf2::R), [`W`](comb_pd_site3_unit2_vt1_conf2::W)."]
pub type COMB_PD_SITE3_UNIT2_VT1_CONF2 =
    crate::Reg<comb_pd_site3_unit2_vt1_conf2::COMB_PD_SITE3_UNIT2_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit3_vt1_conf2::R), [`W`](comb_pd_site3_unit3_vt1_conf2::W)."]
pub type COMB_PD_SITE3_UNIT3_VT1_CONF2 =
    crate::Reg<comb_pd_site3_unit3_vt1_conf2::COMB_PD_SITE3_UNIT3_VT1_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt1_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit0_vt2_conf2::R), [`W`](comb_pd_site3_unit0_vt2_conf2::W)."]
pub type COMB_PD_SITE3_UNIT0_VT2_CONF2 =
    crate::Reg<comb_pd_site3_unit0_vt2_conf2::COMB_PD_SITE3_UNIT0_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit0_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit1_vt2_conf2::R), [`W`](comb_pd_site3_unit1_vt2_conf2::W)."]
pub type COMB_PD_SITE3_UNIT1_VT2_CONF2 =
    crate::Reg<comb_pd_site3_unit1_vt2_conf2::COMB_PD_SITE3_UNIT1_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit1_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit2_vt2_conf2::R), [`W`](comb_pd_site3_unit2_vt2_conf2::W)."]
pub type COMB_PD_SITE3_UNIT2_VT2_CONF2 =
    crate::Reg<comb_pd_site3_unit2_vt2_conf2::COMB_PD_SITE3_UNIT2_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit2_vt2_conf2;
#[doc = "needs desc\n\nRead-write, reset value `0`. Fields: [`R`](comb_pd_site3_unit3_vt2_conf2::R), [`W`](comb_pd_site3_unit3_vt2_conf2::W)."]
pub type COMB_PD_SITE3_UNIT3_VT2_CONF2 =
    crate::Reg<comb_pd_site3_unit3_vt2_conf2::COMB_PD_SITE3_UNIT3_VT2_CONF2_SPEC>;
#[doc = "needs desc"]
pub mod comb_pd_site3_unit3_vt2_conf2;
#[doc = "needs field desc\n\nRead-write, reset value `0`. Fields: [`R`](value_update::R), [`W`](value_update::W)."]
pub type VALUE_UPDATE = crate::Reg<value_update::VALUE_UPDATE_SPEC>;
#[doc = "needs field desc"]
pub mod value_update;
#[doc = "needs field desc\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](bypass_chain::R), [`W`](bypass_chain::W)."]
pub type BYPASS_CHAIN = crate::Reg<bypass_chain::BYPASS_CHAIN_SPEC>;
#[doc = "needs field desc"]
pub mod bypass_chain;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec0::R)."]
pub type DLY_NUM_REC0 = crate::Reg<dly_num_rec0::DLY_NUM_REC0_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec0;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec1::R)."]
pub type DLY_NUM_REC1 = crate::Reg<dly_num_rec1::DLY_NUM_REC1_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec1;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec2::R)."]
pub type DLY_NUM_REC2 = crate::Reg<dly_num_rec2::DLY_NUM_REC2_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec2;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec3::R)."]
pub type DLY_NUM_REC3 = crate::Reg<dly_num_rec3::DLY_NUM_REC3_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec3;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec4::R)."]
pub type DLY_NUM_REC4 = crate::Reg<dly_num_rec4::DLY_NUM_REC4_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec4;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec5::R)."]
pub type DLY_NUM_REC5 = crate::Reg<dly_num_rec5::DLY_NUM_REC5_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec5;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec6::R)."]
pub type DLY_NUM_REC6 = crate::Reg<dly_num_rec6::DLY_NUM_REC6_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec6;
#[doc = "needs field desc\n\nRead-only, reset value `0`. Fields: [`R`](dly_num_rec7::R)."]
pub type DLY_NUM_REC7 = crate::Reg<dly_num_rec7::DLY_NUM_REC7_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec7;
#[doc = "needs field desc\n\nWrite-only, reset value `0`. Fields: [`W`](dly_num_rec_clr::W)."]
pub type DLY_NUM_REC_CLR = crate::Reg<dly_num_rec_clr::DLY_NUM_REC_CLR_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_rec_clr;
#[doc = "needs field desc\n\nRead-write, reset value `0x00ff_ff00`. Fields: [`R`](dly_num_dump_conf::R), [`W`](dly_num_dump_conf::W)."]
pub type DLY_NUM_DUMP_CONF = crate::Reg<dly_num_dump_conf::DLY_NUM_DUMP_CONF_SPEC>;
#[doc = "needs field desc"]
pub mod dly_num_dump_conf;
#[doc = "needs field desc\n\nRead-write, reset value `0x0001_fe01`. Fields: [`R`](pwr_glitch_conf::R), [`W`](pwr_glitch_conf::W)."]
pub type PWR_GLITCH_CONF = crate::Reg<pwr_glitch_conf::PWR_GLITCH_CONF_SPEC>;
#[doc = "needs field desc"]
pub mod pwr_glitch_conf;
#[doc = "needs field desc\n\nRead-write, reset value `0xffff`. Fields: [`R`](dbias_active_time::R), [`W`](dbias_active_time::W)."]
pub type DBIAS_ACTIVE_TIME = crate::Reg<dbias_active_time::DBIAS_ACTIVE_TIME_SPEC>;
#[doc = "needs field desc"]
pub mod dbias_active_time;
#[doc = "needs field desc\n\nRead-write, reset value `0xffff_ffff`. Fields: [`R`](dbias_idle_time::R), [`W`](dbias_idle_time::W)."]
pub type DBIAS_IDLE_TIME = crate::Reg<dbias_idle_time::DBIAS_IDLE_TIME_SPEC>;
#[doc = "needs field desc"]
pub mod dbias_idle_time;
#[doc = "version register\n\nRead-write, reset value `0x0211_2130`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "version register"]
pub mod date;
