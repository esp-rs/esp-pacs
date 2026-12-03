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
    #[doc = "0x00 - reserved"]
    #[inline(always)]
    pub const fn clk_en(self) -> CLK_EN {
        unsafe { <CLK_EN>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - reserved"]
    #[inline(always)]
    pub const fn agent_select(self) -> AGENT_SELECT {
        unsafe { <AGENT_SELECT>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter0(self) -> SEL_AG0_COUNTER0 {
        unsafe { <SEL_AG0_COUNTER0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter0(self) -> SEL_AG1_COUNTER0 {
        unsafe { <SEL_AG1_COUNTER0>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter0(self) -> SEL_AG2_COUNTER0 {
        unsafe { <SEL_AG2_COUNTER0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter0(self) -> SEL_AG3_COUNTER0 {
        unsafe { <SEL_AG3_COUNTER0>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter0(self) -> SEL_AG4_COUNTER0 {
        unsafe { <SEL_AG4_COUNTER0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter0(self) -> SEL_AG5_COUNTER0 {
        unsafe { <SEL_AG5_COUNTER0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter0(self) -> SEL_AG6_COUNTER0 {
        unsafe { <SEL_AG6_COUNTER0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter1(self) -> SEL_AG0_COUNTER1 {
        unsafe { <SEL_AG0_COUNTER1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter1(self) -> SEL_AG1_COUNTER1 {
        unsafe { <SEL_AG1_COUNTER1>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter1(self) -> SEL_AG2_COUNTER1 {
        unsafe { <SEL_AG2_COUNTER1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter1(self) -> SEL_AG3_COUNTER1 {
        unsafe { <SEL_AG3_COUNTER1>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter1(self) -> SEL_AG4_COUNTER1 {
        unsafe { <SEL_AG4_COUNTER1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter1(self) -> SEL_AG5_COUNTER1 {
        unsafe { <SEL_AG5_COUNTER1>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter1(self) -> SEL_AG6_COUNTER1 {
        unsafe { <SEL_AG6_COUNTER1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter2(self) -> SEL_AG0_COUNTER2 {
        unsafe { <SEL_AG0_COUNTER2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter2(self) -> SEL_AG1_COUNTER2 {
        unsafe { <SEL_AG1_COUNTER2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter2(self) -> SEL_AG2_COUNTER2 {
        unsafe { <SEL_AG2_COUNTER2>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter2(self) -> SEL_AG3_COUNTER2 {
        unsafe { <SEL_AG3_COUNTER2>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter2(self) -> SEL_AG4_COUNTER2 {
        unsafe { <SEL_AG4_COUNTER2>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter2(self) -> SEL_AG5_COUNTER2 {
        unsafe { <SEL_AG5_COUNTER2>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter2(self) -> SEL_AG6_COUNTER2 {
        unsafe { <SEL_AG6_COUNTER2>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter3(self) -> SEL_AG0_COUNTER3 {
        unsafe { <SEL_AG0_COUNTER3>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter3(self) -> SEL_AG1_COUNTER3 {
        unsafe { <SEL_AG1_COUNTER3>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter3(self) -> SEL_AG2_COUNTER3 {
        unsafe { <SEL_AG2_COUNTER3>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter3(self) -> SEL_AG3_COUNTER3 {
        unsafe { <SEL_AG3_COUNTER3>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter3(self) -> SEL_AG4_COUNTER3 {
        unsafe { <SEL_AG4_COUNTER3>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter3(self) -> SEL_AG5_COUNTER3 {
        unsafe { <SEL_AG5_COUNTER3>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter3(self) -> SEL_AG6_COUNTER3 {
        unsafe { <SEL_AG6_COUNTER3>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter4(self) -> SEL_AG0_COUNTER4 {
        unsafe { <SEL_AG0_COUNTER4>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter4(self) -> SEL_AG1_COUNTER4 {
        unsafe { <SEL_AG1_COUNTER4>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter4(self) -> SEL_AG2_COUNTER4 {
        unsafe { <SEL_AG2_COUNTER4>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter4(self) -> SEL_AG3_COUNTER4 {
        unsafe { <SEL_AG3_COUNTER4>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter4(self) -> SEL_AG4_COUNTER4 {
        unsafe { <SEL_AG4_COUNTER4>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter4(self) -> SEL_AG5_COUNTER4 {
        unsafe { <SEL_AG5_COUNTER4>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter4(self) -> SEL_AG6_COUNTER4 {
        unsafe { <SEL_AG6_COUNTER4>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter5(self) -> SEL_AG0_COUNTER5 {
        unsafe { <SEL_AG0_COUNTER5>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter5(self) -> SEL_AG1_COUNTER5 {
        unsafe { <SEL_AG1_COUNTER5>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter5(self) -> SEL_AG2_COUNTER5 {
        unsafe { <SEL_AG2_COUNTER5>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter5(self) -> SEL_AG3_COUNTER5 {
        unsafe { <SEL_AG3_COUNTER5>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter5(self) -> SEL_AG4_COUNTER5 {
        unsafe { <SEL_AG4_COUNTER5>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter5(self) -> SEL_AG5_COUNTER5 {
        unsafe { <SEL_AG5_COUNTER5>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter5(self) -> SEL_AG6_COUNTER5 {
        unsafe { <SEL_AG6_COUNTER5>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter6(self) -> SEL_AG0_COUNTER6 {
        unsafe { <SEL_AG0_COUNTER6>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter6(self) -> SEL_AG1_COUNTER6 {
        unsafe { <SEL_AG1_COUNTER6>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter6(self) -> SEL_AG2_COUNTER6 {
        unsafe { <SEL_AG2_COUNTER6>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter6(self) -> SEL_AG3_COUNTER6 {
        unsafe { <SEL_AG3_COUNTER6>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter6(self) -> SEL_AG4_COUNTER6 {
        unsafe { <SEL_AG4_COUNTER6>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter6(self) -> SEL_AG5_COUNTER6 {
        unsafe { <SEL_AG5_COUNTER6>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter6(self) -> SEL_AG6_COUNTER6 {
        unsafe { <SEL_AG6_COUNTER6>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_counter7(self) -> SEL_AG0_COUNTER7 {
        unsafe { <SEL_AG0_COUNTER7>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_counter7(self) -> SEL_AG1_COUNTER7 {
        unsafe { <SEL_AG1_COUNTER7>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_counter7(self) -> SEL_AG2_COUNTER7 {
        unsafe { <SEL_AG2_COUNTER7>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_counter7(self) -> SEL_AG3_COUNTER7 {
        unsafe { <SEL_AG3_COUNTER7>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_counter7(self) -> SEL_AG4_COUNTER7 {
        unsafe { <SEL_AG4_COUNTER7>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_counter7(self) -> SEL_AG5_COUNTER7 {
        unsafe { <SEL_AG5_COUNTER7>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_counter7(self) -> SEL_AG6_COUNTER7 {
        unsafe { <SEL_AG6_COUNTER7>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range0(self) -> SEL_AG0_RANGE0 {
        unsafe { <SEL_AG0_RANGE0>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range0(self) -> SEL_AG1_RANGE0 {
        unsafe { <SEL_AG1_RANGE0>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range0(self) -> SEL_AG2_RANGE0 {
        unsafe { <SEL_AG2_RANGE0>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range0(self) -> SEL_AG3_RANGE0 {
        unsafe { <SEL_AG3_RANGE0>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range0(self) -> SEL_AG4_RANGE0 {
        unsafe { <SEL_AG4_RANGE0>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range0(self) -> SEL_AG5_RANGE0 {
        unsafe { <SEL_AG5_RANGE0>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range0(self) -> SEL_AG6_RANGE0 {
        unsafe { <SEL_AG6_RANGE0>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range1(self) -> SEL_AG0_RANGE1 {
        unsafe { <SEL_AG0_RANGE1>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range1(self) -> SEL_AG1_RANGE1 {
        unsafe { <SEL_AG1_RANGE1>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range1(self) -> SEL_AG2_RANGE1 {
        unsafe { <SEL_AG2_RANGE1>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range1(self) -> SEL_AG3_RANGE1 {
        unsafe { <SEL_AG3_RANGE1>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range1(self) -> SEL_AG4_RANGE1 {
        unsafe { <SEL_AG4_RANGE1>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range1(self) -> SEL_AG5_RANGE1 {
        unsafe { <SEL_AG5_RANGE1>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range1(self) -> SEL_AG6_RANGE1 {
        unsafe { <SEL_AG6_RANGE1>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range2(self) -> SEL_AG0_RANGE2 {
        unsafe { <SEL_AG0_RANGE2>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range2(self) -> SEL_AG1_RANGE2 {
        unsafe { <SEL_AG1_RANGE2>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range2(self) -> SEL_AG2_RANGE2 {
        unsafe { <SEL_AG2_RANGE2>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range2(self) -> SEL_AG3_RANGE2 {
        unsafe { <SEL_AG3_RANGE2>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range2(self) -> SEL_AG4_RANGE2 {
        unsafe { <SEL_AG4_RANGE2>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range2(self) -> SEL_AG5_RANGE2 {
        unsafe { <SEL_AG5_RANGE2>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range2(self) -> SEL_AG6_RANGE2 {
        unsafe { <SEL_AG6_RANGE2>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range3(self) -> SEL_AG0_RANGE3 {
        unsafe { <SEL_AG0_RANGE3>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range3(self) -> SEL_AG1_RANGE3 {
        unsafe { <SEL_AG1_RANGE3>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range3(self) -> SEL_AG2_RANGE3 {
        unsafe { <SEL_AG2_RANGE3>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range3(self) -> SEL_AG3_RANGE3 {
        unsafe { <SEL_AG3_RANGE3>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range3(self) -> SEL_AG4_RANGE3 {
        unsafe { <SEL_AG4_RANGE3>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range3(self) -> SEL_AG5_RANGE3 {
        unsafe { <SEL_AG5_RANGE3>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range3(self) -> SEL_AG6_RANGE3 {
        unsafe { <SEL_AG6_RANGE3>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range4(self) -> SEL_AG0_RANGE4 {
        unsafe { <SEL_AG0_RANGE4>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range4(self) -> SEL_AG1_RANGE4 {
        unsafe { <SEL_AG1_RANGE4>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range4(self) -> SEL_AG2_RANGE4 {
        unsafe { <SEL_AG2_RANGE4>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range4(self) -> SEL_AG3_RANGE4 {
        unsafe { <SEL_AG3_RANGE4>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range4(self) -> SEL_AG4_RANGE4 {
        unsafe { <SEL_AG4_RANGE4>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range4(self) -> SEL_AG5_RANGE4 {
        unsafe { <SEL_AG5_RANGE4>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range4(self) -> SEL_AG6_RANGE4 {
        unsafe { <SEL_AG6_RANGE4>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range5(self) -> SEL_AG0_RANGE5 {
        unsafe { <SEL_AG0_RANGE5>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range5(self) -> SEL_AG1_RANGE5 {
        unsafe { <SEL_AG1_RANGE5>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range5(self) -> SEL_AG2_RANGE5 {
        unsafe { <SEL_AG2_RANGE5>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range5(self) -> SEL_AG3_RANGE5 {
        unsafe { <SEL_AG3_RANGE5>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range5(self) -> SEL_AG4_RANGE5 {
        unsafe { <SEL_AG4_RANGE5>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range5(self) -> SEL_AG5_RANGE5 {
        unsafe { <SEL_AG5_RANGE5>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range5(self) -> SEL_AG6_RANGE5 {
        unsafe { <SEL_AG6_RANGE5>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range6(self) -> SEL_AG0_RANGE6 {
        unsafe { <SEL_AG0_RANGE6>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range6(self) -> SEL_AG1_RANGE6 {
        unsafe { <SEL_AG1_RANGE6>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range6(self) -> SEL_AG2_RANGE6 {
        unsafe { <SEL_AG2_RANGE6>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range6(self) -> SEL_AG3_RANGE6 {
        unsafe { <SEL_AG3_RANGE6>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range6(self) -> SEL_AG4_RANGE6 {
        unsafe { <SEL_AG4_RANGE6>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range6(self) -> SEL_AG5_RANGE6 {
        unsafe { <SEL_AG5_RANGE6>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range6(self) -> SEL_AG6_RANGE6 {
        unsafe { <SEL_AG6_RANGE6>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_range7(self) -> SEL_AG0_RANGE7 {
        unsafe { <SEL_AG0_RANGE7>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_range7(self) -> SEL_AG1_RANGE7 {
        unsafe { <SEL_AG1_RANGE7>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_range7(self) -> SEL_AG2_RANGE7 {
        unsafe { <SEL_AG2_RANGE7>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_range7(self) -> SEL_AG3_RANGE7 {
        unsafe { <SEL_AG3_RANGE7>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_range7(self) -> SEL_AG4_RANGE7 {
        unsafe { <SEL_AG4_RANGE7>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_range7(self) -> SEL_AG5_RANGE7 {
        unsafe { <SEL_AG5_RANGE7>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_range7(self) -> SEL_AG6_RANGE7 {
        unsafe { <SEL_AG6_RANGE7>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_axi_info_record0(self) -> SEL_AG0_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG0_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_axi_info_record0(self) -> SEL_AG1_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG1_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_axi_info_record0(self) -> SEL_AG2_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG2_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_axi_info_record0(self) -> SEL_AG3_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG3_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_axi_info_record0(self) -> SEL_AG4_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG4_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_axi_info_record0(self) -> SEL_AG5_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG5_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_axi_info_record0(self) -> SEL_AG6_RD_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG6_RD_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_axi_info_record1(self) -> SEL_AG0_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG0_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_axi_info_record1(self) -> SEL_AG1_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG1_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_axi_info_record1(self) -> SEL_AG2_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG2_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_axi_info_record1(self) -> SEL_AG3_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG3_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_axi_info_record1(self) -> SEL_AG4_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG4_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_axi_info_record1(self) -> SEL_AG5_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG5_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_axi_info_record1(self) -> SEL_AG6_RD_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG6_RD_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_axi_info_record2(self) -> SEL_AG0_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG0_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_axi_info_record2(self) -> SEL_AG1_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG1_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_axi_info_record2(self) -> SEL_AG2_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG2_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_axi_info_record2(self) -> SEL_AG3_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG3_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
    #[doc = "0x210 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_axi_info_record2(self) -> SEL_AG4_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG4_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(528).cast()) }
    }
    #[doc = "0x214 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_axi_info_record2(self) -> SEL_AG5_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG5_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(532).cast()) }
    }
    #[doc = "0x218 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_axi_info_record2(self) -> SEL_AG6_RD_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG6_RD_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(536).cast()) }
    }
    #[doc = "0x21c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_axi_info_record3(self) -> SEL_AG0_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG0_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(540).cast()) }
    }
    #[doc = "0x220 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_axi_info_record3(self) -> SEL_AG1_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG1_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(544).cast()) }
    }
    #[doc = "0x224 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_axi_info_record3(self) -> SEL_AG2_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG2_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(548).cast()) }
    }
    #[doc = "0x228 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_axi_info_record3(self) -> SEL_AG3_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG3_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(552).cast()) }
    }
    #[doc = "0x22c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_axi_info_record3(self) -> SEL_AG4_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG4_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(556).cast()) }
    }
    #[doc = "0x230 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_axi_info_record3(self) -> SEL_AG5_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG5_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(560).cast()) }
    }
    #[doc = "0x234 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_axi_info_record3(self) -> SEL_AG6_RD_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG6_RD_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(564).cast()) }
    }
    #[doc = "0x238 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_axi_info_record0(self) -> SEL_AG0_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG0_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(568).cast()) }
    }
    #[doc = "0x23c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_axi_info_record0(self) -> SEL_AG1_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG1_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(572).cast()) }
    }
    #[doc = "0x240 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_axi_info_record0(self) -> SEL_AG2_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG2_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(576).cast()) }
    }
    #[doc = "0x244 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_axi_info_record0(self) -> SEL_AG3_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG3_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(580).cast()) }
    }
    #[doc = "0x248 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_axi_info_record0(self) -> SEL_AG4_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG4_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(584).cast()) }
    }
    #[doc = "0x24c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_axi_info_record0(self) -> SEL_AG5_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG5_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(588).cast()) }
    }
    #[doc = "0x250 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_axi_info_record0(self) -> SEL_AG6_WR_AXI_INFO_RECORD0 {
        unsafe { <SEL_AG6_WR_AXI_INFO_RECORD0>::from_ptr(self.ptr.wrapping_add(592).cast()) }
    }
    #[doc = "0x254 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_axi_info_record1(self) -> SEL_AG0_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG0_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(596).cast()) }
    }
    #[doc = "0x258 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_axi_info_record1(self) -> SEL_AG1_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG1_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(600).cast()) }
    }
    #[doc = "0x25c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_axi_info_record1(self) -> SEL_AG2_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG2_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(604).cast()) }
    }
    #[doc = "0x260 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_axi_info_record1(self) -> SEL_AG3_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG3_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(608).cast()) }
    }
    #[doc = "0x264 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_axi_info_record1(self) -> SEL_AG4_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG4_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(612).cast()) }
    }
    #[doc = "0x268 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_axi_info_record1(self) -> SEL_AG5_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG5_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(616).cast()) }
    }
    #[doc = "0x26c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_axi_info_record1(self) -> SEL_AG6_WR_AXI_INFO_RECORD1 {
        unsafe { <SEL_AG6_WR_AXI_INFO_RECORD1>::from_ptr(self.ptr.wrapping_add(620).cast()) }
    }
    #[doc = "0x270 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_axi_info_record2(self) -> SEL_AG0_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG0_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(624).cast()) }
    }
    #[doc = "0x274 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_axi_info_record2(self) -> SEL_AG1_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG1_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(628).cast()) }
    }
    #[doc = "0x278 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_axi_info_record2(self) -> SEL_AG2_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG2_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(632).cast()) }
    }
    #[doc = "0x27c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_axi_info_record2(self) -> SEL_AG3_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG3_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(636).cast()) }
    }
    #[doc = "0x280 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_axi_info_record2(self) -> SEL_AG4_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG4_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(640).cast()) }
    }
    #[doc = "0x284 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_axi_info_record2(self) -> SEL_AG5_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG5_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(644).cast()) }
    }
    #[doc = "0x288 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_axi_info_record2(self) -> SEL_AG6_WR_AXI_INFO_RECORD2 {
        unsafe { <SEL_AG6_WR_AXI_INFO_RECORD2>::from_ptr(self.ptr.wrapping_add(648).cast()) }
    }
    #[doc = "0x28c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_axi_info_record3(self) -> SEL_AG0_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG0_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(652).cast()) }
    }
    #[doc = "0x290 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_axi_info_record3(self) -> SEL_AG1_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG1_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(656).cast()) }
    }
    #[doc = "0x294 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_axi_info_record3(self) -> SEL_AG2_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG2_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(660).cast()) }
    }
    #[doc = "0x298 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_axi_info_record3(self) -> SEL_AG3_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG3_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(664).cast()) }
    }
    #[doc = "0x29c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_axi_info_record3(self) -> SEL_AG4_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG4_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(668).cast()) }
    }
    #[doc = "0x2a0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_axi_info_record3(self) -> SEL_AG5_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG5_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(672).cast()) }
    }
    #[doc = "0x2a4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_axi_info_record3(self) -> SEL_AG6_WR_AXI_INFO_RECORD3 {
        unsafe { <SEL_AG6_WR_AXI_INFO_RECORD3>::from_ptr(self.ptr.wrapping_add(676).cast()) }
    }
    #[doc = "0x2a8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_ins_bandw_data0(self) -> SEL_AG0_INS_BANDW_DATA0 {
        unsafe { <SEL_AG0_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(680).cast()) }
    }
    #[doc = "0x2ac - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_ins_bandw_data0(self) -> SEL_AG1_INS_BANDW_DATA0 {
        unsafe { <SEL_AG1_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(684).cast()) }
    }
    #[doc = "0x2b0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_ins_bandw_data0(self) -> SEL_AG2_INS_BANDW_DATA0 {
        unsafe { <SEL_AG2_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(688).cast()) }
    }
    #[doc = "0x2b4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_ins_bandw_data0(self) -> SEL_AG3_INS_BANDW_DATA0 {
        unsafe { <SEL_AG3_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(692).cast()) }
    }
    #[doc = "0x2b8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_ins_bandw_data0(self) -> SEL_AG4_INS_BANDW_DATA0 {
        unsafe { <SEL_AG4_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(696).cast()) }
    }
    #[doc = "0x2bc - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_ins_bandw_data0(self) -> SEL_AG5_INS_BANDW_DATA0 {
        unsafe { <SEL_AG5_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(700).cast()) }
    }
    #[doc = "0x2c0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_ins_bandw_data0(self) -> SEL_AG6_INS_BANDW_DATA0 {
        unsafe { <SEL_AG6_INS_BANDW_DATA0>::from_ptr(self.ptr.wrapping_add(704).cast()) }
    }
    #[doc = "0x2c4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_ins_bandw_data1(self) -> SEL_AG0_INS_BANDW_DATA1 {
        unsafe { <SEL_AG0_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(708).cast()) }
    }
    #[doc = "0x2c8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_ins_bandw_data1(self) -> SEL_AG1_INS_BANDW_DATA1 {
        unsafe { <SEL_AG1_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(712).cast()) }
    }
    #[doc = "0x2cc - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_ins_bandw_data1(self) -> SEL_AG2_INS_BANDW_DATA1 {
        unsafe { <SEL_AG2_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(716).cast()) }
    }
    #[doc = "0x2d0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_ins_bandw_data1(self) -> SEL_AG3_INS_BANDW_DATA1 {
        unsafe { <SEL_AG3_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(720).cast()) }
    }
    #[doc = "0x2d4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_ins_bandw_data1(self) -> SEL_AG4_INS_BANDW_DATA1 {
        unsafe { <SEL_AG4_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(724).cast()) }
    }
    #[doc = "0x2d8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_ins_bandw_data1(self) -> SEL_AG5_INS_BANDW_DATA1 {
        unsafe { <SEL_AG5_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(728).cast()) }
    }
    #[doc = "0x2dc - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_ins_bandw_data1(self) -> SEL_AG6_INS_BANDW_DATA1 {
        unsafe { <SEL_AG6_INS_BANDW_DATA1>::from_ptr(self.ptr.wrapping_add(732).cast()) }
    }
    #[doc = "0x2e0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_ins_bandw_data2(self) -> SEL_AG0_INS_BANDW_DATA2 {
        unsafe { <SEL_AG0_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(736).cast()) }
    }
    #[doc = "0x2e4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_ins_bandw_data2(self) -> SEL_AG1_INS_BANDW_DATA2 {
        unsafe { <SEL_AG1_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(740).cast()) }
    }
    #[doc = "0x2e8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_ins_bandw_data2(self) -> SEL_AG2_INS_BANDW_DATA2 {
        unsafe { <SEL_AG2_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(744).cast()) }
    }
    #[doc = "0x2ec - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_ins_bandw_data2(self) -> SEL_AG3_INS_BANDW_DATA2 {
        unsafe { <SEL_AG3_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(748).cast()) }
    }
    #[doc = "0x2f0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_ins_bandw_data2(self) -> SEL_AG4_INS_BANDW_DATA2 {
        unsafe { <SEL_AG4_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(752).cast()) }
    }
    #[doc = "0x2f4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_ins_bandw_data2(self) -> SEL_AG5_INS_BANDW_DATA2 {
        unsafe { <SEL_AG5_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(756).cast()) }
    }
    #[doc = "0x2f8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_ins_bandw_data2(self) -> SEL_AG6_INS_BANDW_DATA2 {
        unsafe { <SEL_AG6_INS_BANDW_DATA2>::from_ptr(self.ptr.wrapping_add(760).cast()) }
    }
    #[doc = "0x2fc - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_ins_bandw_data3(self) -> SEL_AG0_INS_BANDW_DATA3 {
        unsafe { <SEL_AG0_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(764).cast()) }
    }
    #[doc = "0x300 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_ins_bandw_data3(self) -> SEL_AG1_INS_BANDW_DATA3 {
        unsafe { <SEL_AG1_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(768).cast()) }
    }
    #[doc = "0x304 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_ins_bandw_data3(self) -> SEL_AG2_INS_BANDW_DATA3 {
        unsafe { <SEL_AG2_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(772).cast()) }
    }
    #[doc = "0x308 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_ins_bandw_data3(self) -> SEL_AG3_INS_BANDW_DATA3 {
        unsafe { <SEL_AG3_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(776).cast()) }
    }
    #[doc = "0x30c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_ins_bandw_data3(self) -> SEL_AG4_INS_BANDW_DATA3 {
        unsafe { <SEL_AG4_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(780).cast()) }
    }
    #[doc = "0x310 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_ins_bandw_data3(self) -> SEL_AG5_INS_BANDW_DATA3 {
        unsafe { <SEL_AG5_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(784).cast()) }
    }
    #[doc = "0x314 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_ins_bandw_data3(self) -> SEL_AG6_INS_BANDW_DATA3 {
        unsafe { <SEL_AG6_INS_BANDW_DATA3>::from_ptr(self.ptr.wrapping_add(788).cast()) }
    }
    #[doc = "0x318 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range0(self) -> SEL_AG0_METRIC_RANGE0 {
        unsafe { <SEL_AG0_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(792).cast()) }
    }
    #[doc = "0x31c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range0(self) -> SEL_AG1_METRIC_RANGE0 {
        unsafe { <SEL_AG1_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(796).cast()) }
    }
    #[doc = "0x320 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range0(self) -> SEL_AG2_METRIC_RANGE0 {
        unsafe { <SEL_AG2_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(800).cast()) }
    }
    #[doc = "0x324 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range0(self) -> SEL_AG3_METRIC_RANGE0 {
        unsafe { <SEL_AG3_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(804).cast()) }
    }
    #[doc = "0x328 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range0(self) -> SEL_AG4_METRIC_RANGE0 {
        unsafe { <SEL_AG4_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(808).cast()) }
    }
    #[doc = "0x32c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range0(self) -> SEL_AG5_METRIC_RANGE0 {
        unsafe { <SEL_AG5_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(812).cast()) }
    }
    #[doc = "0x330 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range0(self) -> SEL_AG6_METRIC_RANGE0 {
        unsafe { <SEL_AG6_METRIC_RANGE0>::from_ptr(self.ptr.wrapping_add(816).cast()) }
    }
    #[doc = "0x334 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range1(self) -> SEL_AG0_METRIC_RANGE1 {
        unsafe { <SEL_AG0_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(820).cast()) }
    }
    #[doc = "0x338 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range1(self) -> SEL_AG1_METRIC_RANGE1 {
        unsafe { <SEL_AG1_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(824).cast()) }
    }
    #[doc = "0x33c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range1(self) -> SEL_AG2_METRIC_RANGE1 {
        unsafe { <SEL_AG2_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(828).cast()) }
    }
    #[doc = "0x340 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range1(self) -> SEL_AG3_METRIC_RANGE1 {
        unsafe { <SEL_AG3_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(832).cast()) }
    }
    #[doc = "0x344 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range1(self) -> SEL_AG4_METRIC_RANGE1 {
        unsafe { <SEL_AG4_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(836).cast()) }
    }
    #[doc = "0x348 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range1(self) -> SEL_AG5_METRIC_RANGE1 {
        unsafe { <SEL_AG5_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(840).cast()) }
    }
    #[doc = "0x34c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range1(self) -> SEL_AG6_METRIC_RANGE1 {
        unsafe { <SEL_AG6_METRIC_RANGE1>::from_ptr(self.ptr.wrapping_add(844).cast()) }
    }
    #[doc = "0x350 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range2(self) -> SEL_AG0_METRIC_RANGE2 {
        unsafe { <SEL_AG0_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(848).cast()) }
    }
    #[doc = "0x354 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range2(self) -> SEL_AG1_METRIC_RANGE2 {
        unsafe { <SEL_AG1_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(852).cast()) }
    }
    #[doc = "0x358 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range2(self) -> SEL_AG2_METRIC_RANGE2 {
        unsafe { <SEL_AG2_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(856).cast()) }
    }
    #[doc = "0x35c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range2(self) -> SEL_AG3_METRIC_RANGE2 {
        unsafe { <SEL_AG3_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(860).cast()) }
    }
    #[doc = "0x360 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range2(self) -> SEL_AG4_METRIC_RANGE2 {
        unsafe { <SEL_AG4_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(864).cast()) }
    }
    #[doc = "0x364 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range2(self) -> SEL_AG5_METRIC_RANGE2 {
        unsafe { <SEL_AG5_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(868).cast()) }
    }
    #[doc = "0x368 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range2(self) -> SEL_AG6_METRIC_RANGE2 {
        unsafe { <SEL_AG6_METRIC_RANGE2>::from_ptr(self.ptr.wrapping_add(872).cast()) }
    }
    #[doc = "0x36c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range3(self) -> SEL_AG0_METRIC_RANGE3 {
        unsafe { <SEL_AG0_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(876).cast()) }
    }
    #[doc = "0x370 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range3(self) -> SEL_AG1_METRIC_RANGE3 {
        unsafe { <SEL_AG1_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(880).cast()) }
    }
    #[doc = "0x374 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range3(self) -> SEL_AG2_METRIC_RANGE3 {
        unsafe { <SEL_AG2_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(884).cast()) }
    }
    #[doc = "0x378 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range3(self) -> SEL_AG3_METRIC_RANGE3 {
        unsafe { <SEL_AG3_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(888).cast()) }
    }
    #[doc = "0x37c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range3(self) -> SEL_AG4_METRIC_RANGE3 {
        unsafe { <SEL_AG4_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(892).cast()) }
    }
    #[doc = "0x380 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range3(self) -> SEL_AG5_METRIC_RANGE3 {
        unsafe { <SEL_AG5_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(896).cast()) }
    }
    #[doc = "0x384 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range3(self) -> SEL_AG6_METRIC_RANGE3 {
        unsafe { <SEL_AG6_METRIC_RANGE3>::from_ptr(self.ptr.wrapping_add(900).cast()) }
    }
    #[doc = "0x388 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range4(self) -> SEL_AG0_METRIC_RANGE4 {
        unsafe { <SEL_AG0_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(904).cast()) }
    }
    #[doc = "0x38c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range4(self) -> SEL_AG1_METRIC_RANGE4 {
        unsafe { <SEL_AG1_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(908).cast()) }
    }
    #[doc = "0x390 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range4(self) -> SEL_AG2_METRIC_RANGE4 {
        unsafe { <SEL_AG2_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(912).cast()) }
    }
    #[doc = "0x394 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range4(self) -> SEL_AG3_METRIC_RANGE4 {
        unsafe { <SEL_AG3_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(916).cast()) }
    }
    #[doc = "0x398 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range4(self) -> SEL_AG4_METRIC_RANGE4 {
        unsafe { <SEL_AG4_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(920).cast()) }
    }
    #[doc = "0x39c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range4(self) -> SEL_AG5_METRIC_RANGE4 {
        unsafe { <SEL_AG5_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(924).cast()) }
    }
    #[doc = "0x3a0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range4(self) -> SEL_AG6_METRIC_RANGE4 {
        unsafe { <SEL_AG6_METRIC_RANGE4>::from_ptr(self.ptr.wrapping_add(928).cast()) }
    }
    #[doc = "0x3a4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range5(self) -> SEL_AG0_METRIC_RANGE5 {
        unsafe { <SEL_AG0_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(932).cast()) }
    }
    #[doc = "0x3a8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range5(self) -> SEL_AG1_METRIC_RANGE5 {
        unsafe { <SEL_AG1_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(936).cast()) }
    }
    #[doc = "0x3ac - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range5(self) -> SEL_AG2_METRIC_RANGE5 {
        unsafe { <SEL_AG2_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(940).cast()) }
    }
    #[doc = "0x3b0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range5(self) -> SEL_AG3_METRIC_RANGE5 {
        unsafe { <SEL_AG3_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(944).cast()) }
    }
    #[doc = "0x3b4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range5(self) -> SEL_AG4_METRIC_RANGE5 {
        unsafe { <SEL_AG4_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(948).cast()) }
    }
    #[doc = "0x3b8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range5(self) -> SEL_AG5_METRIC_RANGE5 {
        unsafe { <SEL_AG5_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(952).cast()) }
    }
    #[doc = "0x3bc - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range5(self) -> SEL_AG6_METRIC_RANGE5 {
        unsafe { <SEL_AG6_METRIC_RANGE5>::from_ptr(self.ptr.wrapping_add(956).cast()) }
    }
    #[doc = "0x3c0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range6(self) -> SEL_AG0_METRIC_RANGE6 {
        unsafe { <SEL_AG0_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(960).cast()) }
    }
    #[doc = "0x3c4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range6(self) -> SEL_AG1_METRIC_RANGE6 {
        unsafe { <SEL_AG1_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(964).cast()) }
    }
    #[doc = "0x3c8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range6(self) -> SEL_AG2_METRIC_RANGE6 {
        unsafe { <SEL_AG2_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(968).cast()) }
    }
    #[doc = "0x3cc - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range6(self) -> SEL_AG3_METRIC_RANGE6 {
        unsafe { <SEL_AG3_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(972).cast()) }
    }
    #[doc = "0x3d0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range6(self) -> SEL_AG4_METRIC_RANGE6 {
        unsafe { <SEL_AG4_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(976).cast()) }
    }
    #[doc = "0x3d4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range6(self) -> SEL_AG5_METRIC_RANGE6 {
        unsafe { <SEL_AG5_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(980).cast()) }
    }
    #[doc = "0x3d8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range6(self) -> SEL_AG6_METRIC_RANGE6 {
        unsafe { <SEL_AG6_METRIC_RANGE6>::from_ptr(self.ptr.wrapping_add(984).cast()) }
    }
    #[doc = "0x3dc - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_range7(self) -> SEL_AG0_METRIC_RANGE7 {
        unsafe { <SEL_AG0_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(988).cast()) }
    }
    #[doc = "0x3e0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_range7(self) -> SEL_AG1_METRIC_RANGE7 {
        unsafe { <SEL_AG1_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(992).cast()) }
    }
    #[doc = "0x3e4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_range7(self) -> SEL_AG2_METRIC_RANGE7 {
        unsafe { <SEL_AG2_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(996).cast()) }
    }
    #[doc = "0x3e8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_range7(self) -> SEL_AG3_METRIC_RANGE7 {
        unsafe { <SEL_AG3_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(1000).cast()) }
    }
    #[doc = "0x3ec - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_range7(self) -> SEL_AG4_METRIC_RANGE7 {
        unsafe { <SEL_AG4_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(1004).cast()) }
    }
    #[doc = "0x3f0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_range7(self) -> SEL_AG5_METRIC_RANGE7 {
        unsafe { <SEL_AG5_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(1008).cast()) }
    }
    #[doc = "0x3f4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_range7(self) -> SEL_AG6_METRIC_RANGE7 {
        unsafe { <SEL_AG6_METRIC_RANGE7>::from_ptr(self.ptr.wrapping_add(1012).cast()) }
    }
    #[doc = "0x3f8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_mask0(self) -> SEL_AG0_RD_ADDR_MASK0 {
        unsafe { <SEL_AG0_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1016).cast()) }
    }
    #[doc = "0x3fc - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_mask0(self) -> SEL_AG1_RD_ADDR_MASK0 {
        unsafe { <SEL_AG1_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1020).cast()) }
    }
    #[doc = "0x400 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_mask0(self) -> SEL_AG2_RD_ADDR_MASK0 {
        unsafe { <SEL_AG2_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1024).cast()) }
    }
    #[doc = "0x404 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_mask0(self) -> SEL_AG3_RD_ADDR_MASK0 {
        unsafe { <SEL_AG3_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1028).cast()) }
    }
    #[doc = "0x408 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_mask0(self) -> SEL_AG4_RD_ADDR_MASK0 {
        unsafe { <SEL_AG4_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1032).cast()) }
    }
    #[doc = "0x40c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_mask0(self) -> SEL_AG5_RD_ADDR_MASK0 {
        unsafe { <SEL_AG5_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1036).cast()) }
    }
    #[doc = "0x410 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_mask0(self) -> SEL_AG6_RD_ADDR_MASK0 {
        unsafe { <SEL_AG6_RD_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1040).cast()) }
    }
    #[doc = "0x414 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_mask1(self) -> SEL_AG0_RD_ADDR_MASK1 {
        unsafe { <SEL_AG0_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1044).cast()) }
    }
    #[doc = "0x418 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_mask1(self) -> SEL_AG1_RD_ADDR_MASK1 {
        unsafe { <SEL_AG1_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1048).cast()) }
    }
    #[doc = "0x41c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_mask1(self) -> SEL_AG2_RD_ADDR_MASK1 {
        unsafe { <SEL_AG2_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1052).cast()) }
    }
    #[doc = "0x420 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_mask1(self) -> SEL_AG3_RD_ADDR_MASK1 {
        unsafe { <SEL_AG3_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1056).cast()) }
    }
    #[doc = "0x424 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_mask1(self) -> SEL_AG4_RD_ADDR_MASK1 {
        unsafe { <SEL_AG4_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1060).cast()) }
    }
    #[doc = "0x428 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_mask1(self) -> SEL_AG5_RD_ADDR_MASK1 {
        unsafe { <SEL_AG5_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1064).cast()) }
    }
    #[doc = "0x42c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_mask1(self) -> SEL_AG6_RD_ADDR_MASK1 {
        unsafe { <SEL_AG6_RD_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1068).cast()) }
    }
    #[doc = "0x430 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_mask2(self) -> SEL_AG0_RD_ADDR_MASK2 {
        unsafe { <SEL_AG0_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1072).cast()) }
    }
    #[doc = "0x434 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_mask2(self) -> SEL_AG1_RD_ADDR_MASK2 {
        unsafe { <SEL_AG1_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1076).cast()) }
    }
    #[doc = "0x438 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_mask2(self) -> SEL_AG2_RD_ADDR_MASK2 {
        unsafe { <SEL_AG2_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1080).cast()) }
    }
    #[doc = "0x43c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_mask2(self) -> SEL_AG3_RD_ADDR_MASK2 {
        unsafe { <SEL_AG3_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1084).cast()) }
    }
    #[doc = "0x440 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_mask2(self) -> SEL_AG4_RD_ADDR_MASK2 {
        unsafe { <SEL_AG4_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1088).cast()) }
    }
    #[doc = "0x444 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_mask2(self) -> SEL_AG5_RD_ADDR_MASK2 {
        unsafe { <SEL_AG5_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1092).cast()) }
    }
    #[doc = "0x448 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_mask2(self) -> SEL_AG6_RD_ADDR_MASK2 {
        unsafe { <SEL_AG6_RD_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1096).cast()) }
    }
    #[doc = "0x44c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_mask0(self) -> SEL_AG0_WR_ADDR_MASK0 {
        unsafe { <SEL_AG0_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1100).cast()) }
    }
    #[doc = "0x450 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_mask0(self) -> SEL_AG1_WR_ADDR_MASK0 {
        unsafe { <SEL_AG1_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1104).cast()) }
    }
    #[doc = "0x454 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_mask0(self) -> SEL_AG2_WR_ADDR_MASK0 {
        unsafe { <SEL_AG2_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1108).cast()) }
    }
    #[doc = "0x458 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_mask0(self) -> SEL_AG3_WR_ADDR_MASK0 {
        unsafe { <SEL_AG3_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1112).cast()) }
    }
    #[doc = "0x45c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_mask0(self) -> SEL_AG4_WR_ADDR_MASK0 {
        unsafe { <SEL_AG4_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1116).cast()) }
    }
    #[doc = "0x460 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_mask0(self) -> SEL_AG5_WR_ADDR_MASK0 {
        unsafe { <SEL_AG5_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1120).cast()) }
    }
    #[doc = "0x464 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_mask0(self) -> SEL_AG6_WR_ADDR_MASK0 {
        unsafe { <SEL_AG6_WR_ADDR_MASK0>::from_ptr(self.ptr.wrapping_add(1124).cast()) }
    }
    #[doc = "0x468 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_mask1(self) -> SEL_AG0_WR_ADDR_MASK1 {
        unsafe { <SEL_AG0_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1128).cast()) }
    }
    #[doc = "0x46c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_mask1(self) -> SEL_AG1_WR_ADDR_MASK1 {
        unsafe { <SEL_AG1_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1132).cast()) }
    }
    #[doc = "0x470 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_mask1(self) -> SEL_AG2_WR_ADDR_MASK1 {
        unsafe { <SEL_AG2_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1136).cast()) }
    }
    #[doc = "0x474 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_mask1(self) -> SEL_AG3_WR_ADDR_MASK1 {
        unsafe { <SEL_AG3_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1140).cast()) }
    }
    #[doc = "0x478 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_mask1(self) -> SEL_AG4_WR_ADDR_MASK1 {
        unsafe { <SEL_AG4_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1144).cast()) }
    }
    #[doc = "0x47c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_mask1(self) -> SEL_AG5_WR_ADDR_MASK1 {
        unsafe { <SEL_AG5_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1148).cast()) }
    }
    #[doc = "0x480 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_mask1(self) -> SEL_AG6_WR_ADDR_MASK1 {
        unsafe { <SEL_AG6_WR_ADDR_MASK1>::from_ptr(self.ptr.wrapping_add(1152).cast()) }
    }
    #[doc = "0x484 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_mask2(self) -> SEL_AG0_WR_ADDR_MASK2 {
        unsafe { <SEL_AG0_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1156).cast()) }
    }
    #[doc = "0x488 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_mask2(self) -> SEL_AG1_WR_ADDR_MASK2 {
        unsafe { <SEL_AG1_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1160).cast()) }
    }
    #[doc = "0x48c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_mask2(self) -> SEL_AG2_WR_ADDR_MASK2 {
        unsafe { <SEL_AG2_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1164).cast()) }
    }
    #[doc = "0x490 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_mask2(self) -> SEL_AG3_WR_ADDR_MASK2 {
        unsafe { <SEL_AG3_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1168).cast()) }
    }
    #[doc = "0x494 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_mask2(self) -> SEL_AG4_WR_ADDR_MASK2 {
        unsafe { <SEL_AG4_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1172).cast()) }
    }
    #[doc = "0x498 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_mask2(self) -> SEL_AG5_WR_ADDR_MASK2 {
        unsafe { <SEL_AG5_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1176).cast()) }
    }
    #[doc = "0x49c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_mask2(self) -> SEL_AG6_WR_ADDR_MASK2 {
        unsafe { <SEL_AG6_WR_ADDR_MASK2>::from_ptr(self.ptr.wrapping_add(1180).cast()) }
    }
    #[doc = "0x4a0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_filter0(self) -> SEL_AG0_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG0_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1184).cast()) }
    }
    #[doc = "0x4a4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_filter0(self) -> SEL_AG1_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG1_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1188).cast()) }
    }
    #[doc = "0x4a8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_filter0(self) -> SEL_AG2_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG2_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1192).cast()) }
    }
    #[doc = "0x4ac - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_filter0(self) -> SEL_AG3_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG3_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1196).cast()) }
    }
    #[doc = "0x4b0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_filter0(self) -> SEL_AG4_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG4_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1200).cast()) }
    }
    #[doc = "0x4b4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_filter0(self) -> SEL_AG5_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG5_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1204).cast()) }
    }
    #[doc = "0x4b8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_filter0(self) -> SEL_AG6_RD_ADDR_FILTER0 {
        unsafe { <SEL_AG6_RD_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1208).cast()) }
    }
    #[doc = "0x4bc - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_filter1(self) -> SEL_AG0_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG0_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1212).cast()) }
    }
    #[doc = "0x4c0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_filter1(self) -> SEL_AG1_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG1_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1216).cast()) }
    }
    #[doc = "0x4c4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_filter1(self) -> SEL_AG2_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG2_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1220).cast()) }
    }
    #[doc = "0x4c8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_filter1(self) -> SEL_AG3_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG3_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1224).cast()) }
    }
    #[doc = "0x4cc - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_filter1(self) -> SEL_AG4_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG4_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1228).cast()) }
    }
    #[doc = "0x4d0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_filter1(self) -> SEL_AG5_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG5_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1232).cast()) }
    }
    #[doc = "0x4d4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_filter1(self) -> SEL_AG6_RD_ADDR_FILTER1 {
        unsafe { <SEL_AG6_RD_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1236).cast()) }
    }
    #[doc = "0x4d8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_addr_filter2(self) -> SEL_AG0_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG0_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1240).cast()) }
    }
    #[doc = "0x4dc - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_addr_filter2(self) -> SEL_AG1_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG1_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1244).cast()) }
    }
    #[doc = "0x4e0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_addr_filter2(self) -> SEL_AG2_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG2_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1248).cast()) }
    }
    #[doc = "0x4e4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_addr_filter2(self) -> SEL_AG3_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG3_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1252).cast()) }
    }
    #[doc = "0x4e8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_addr_filter2(self) -> SEL_AG4_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG4_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1256).cast()) }
    }
    #[doc = "0x4ec - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_addr_filter2(self) -> SEL_AG5_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG5_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1260).cast()) }
    }
    #[doc = "0x4f0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_addr_filter2(self) -> SEL_AG6_RD_ADDR_FILTER2 {
        unsafe { <SEL_AG6_RD_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1264).cast()) }
    }
    #[doc = "0x4f4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_filter0(self) -> SEL_AG0_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG0_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1268).cast()) }
    }
    #[doc = "0x4f8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_filter0(self) -> SEL_AG1_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG1_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1272).cast()) }
    }
    #[doc = "0x4fc - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_filter0(self) -> SEL_AG2_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG2_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1276).cast()) }
    }
    #[doc = "0x500 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_filter0(self) -> SEL_AG3_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG3_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1280).cast()) }
    }
    #[doc = "0x504 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_filter0(self) -> SEL_AG4_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG4_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1284).cast()) }
    }
    #[doc = "0x508 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_filter0(self) -> SEL_AG5_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG5_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1288).cast()) }
    }
    #[doc = "0x50c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_filter0(self) -> SEL_AG6_WR_ADDR_FILTER0 {
        unsafe { <SEL_AG6_WR_ADDR_FILTER0>::from_ptr(self.ptr.wrapping_add(1292).cast()) }
    }
    #[doc = "0x510 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_filter1(self) -> SEL_AG0_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG0_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1296).cast()) }
    }
    #[doc = "0x514 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_filter1(self) -> SEL_AG1_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG1_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1300).cast()) }
    }
    #[doc = "0x518 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_filter1(self) -> SEL_AG2_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG2_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1304).cast()) }
    }
    #[doc = "0x51c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_filter1(self) -> SEL_AG3_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG3_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1308).cast()) }
    }
    #[doc = "0x520 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_filter1(self) -> SEL_AG4_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG4_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1312).cast()) }
    }
    #[doc = "0x524 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_filter1(self) -> SEL_AG5_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG5_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1316).cast()) }
    }
    #[doc = "0x528 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_filter1(self) -> SEL_AG6_WR_ADDR_FILTER1 {
        unsafe { <SEL_AG6_WR_ADDR_FILTER1>::from_ptr(self.ptr.wrapping_add(1320).cast()) }
    }
    #[doc = "0x52c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_addr_filter2(self) -> SEL_AG0_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG0_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1324).cast()) }
    }
    #[doc = "0x530 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_addr_filter2(self) -> SEL_AG1_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG1_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1328).cast()) }
    }
    #[doc = "0x534 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_addr_filter2(self) -> SEL_AG2_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG2_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1332).cast()) }
    }
    #[doc = "0x538 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_addr_filter2(self) -> SEL_AG3_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG3_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1336).cast()) }
    }
    #[doc = "0x53c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_addr_filter2(self) -> SEL_AG4_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG4_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1340).cast()) }
    }
    #[doc = "0x540 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_addr_filter2(self) -> SEL_AG5_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG5_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1344).cast()) }
    }
    #[doc = "0x544 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_addr_filter2(self) -> SEL_AG6_WR_ADDR_FILTER2 {
        unsafe { <SEL_AG6_WR_ADDR_FILTER2>::from_ptr(self.ptr.wrapping_add(1348).cast()) }
    }
    #[doc = "0x548 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_select1(self) -> SEL_AG0_METRIC_SELECT1 {
        unsafe { <SEL_AG0_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1352).cast()) }
    }
    #[doc = "0x54c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_select1(self) -> SEL_AG1_METRIC_SELECT1 {
        unsafe { <SEL_AG1_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1356).cast()) }
    }
    #[doc = "0x550 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_select1(self) -> SEL_AG2_METRIC_SELECT1 {
        unsafe { <SEL_AG2_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1360).cast()) }
    }
    #[doc = "0x554 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_select1(self) -> SEL_AG3_METRIC_SELECT1 {
        unsafe { <SEL_AG3_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1364).cast()) }
    }
    #[doc = "0x558 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_select1(self) -> SEL_AG4_METRIC_SELECT1 {
        unsafe { <SEL_AG4_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1368).cast()) }
    }
    #[doc = "0x55c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_select1(self) -> SEL_AG5_METRIC_SELECT1 {
        unsafe { <SEL_AG5_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1372).cast()) }
    }
    #[doc = "0x560 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_select1(self) -> SEL_AG6_METRIC_SELECT1 {
        unsafe { <SEL_AG6_METRIC_SELECT1>::from_ptr(self.ptr.wrapping_add(1376).cast()) }
    }
    #[doc = "0x564 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_metric_select2(self) -> SEL_AG0_METRIC_SELECT2 {
        unsafe { <SEL_AG0_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1380).cast()) }
    }
    #[doc = "0x568 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_metric_select2(self) -> SEL_AG1_METRIC_SELECT2 {
        unsafe { <SEL_AG1_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1384).cast()) }
    }
    #[doc = "0x56c - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_metric_select2(self) -> SEL_AG2_METRIC_SELECT2 {
        unsafe { <SEL_AG2_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1388).cast()) }
    }
    #[doc = "0x570 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_metric_select2(self) -> SEL_AG3_METRIC_SELECT2 {
        unsafe { <SEL_AG3_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1392).cast()) }
    }
    #[doc = "0x574 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_metric_select2(self) -> SEL_AG4_METRIC_SELECT2 {
        unsafe { <SEL_AG4_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1396).cast()) }
    }
    #[doc = "0x578 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_metric_select2(self) -> SEL_AG5_METRIC_SELECT2 {
        unsafe { <SEL_AG5_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1400).cast()) }
    }
    #[doc = "0x57c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_metric_select2(self) -> SEL_AG6_METRIC_SELECT2 {
        unsafe { <SEL_AG6_METRIC_SELECT2>::from_ptr(self.ptr.wrapping_add(1404).cast()) }
    }
    #[doc = "0x580 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_rd_addr_region_sel(self) -> SEL_AG_RD_ADDR_REGION_SEL {
        unsafe { <SEL_AG_RD_ADDR_REGION_SEL>::from_ptr(self.ptr.wrapping_add(1408).cast()) }
    }
    #[doc = "0x584 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_wr_addr_region_sel(self) -> SEL_AG_WR_ADDR_REGION_SEL {
        unsafe { <SEL_AG_WR_ADDR_REGION_SEL>::from_ptr(self.ptr.wrapping_add(1412).cast()) }
    }
    #[doc = "0x588 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_addr_filter_en(self) -> SEL_AG_ADDR_FILTER_EN {
        unsafe { <SEL_AG_ADDR_FILTER_EN>::from_ptr(self.ptr.wrapping_add(1416).cast()) }
    }
    #[doc = "0x58c - reserved"]
    #[inline(always)]
    pub const fn sel_ag_sw_record_stop_en(self) -> SEL_AG_SW_RECORD_STOP_EN {
        unsafe { <SEL_AG_SW_RECORD_STOP_EN>::from_ptr(self.ptr.wrapping_add(1420).cast()) }
    }
    #[doc = "0x590 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_sw_record_stop_clr(self) -> SEL_AG_SW_RECORD_STOP_CLR {
        unsafe { <SEL_AG_SW_RECORD_STOP_CLR>::from_ptr(self.ptr.wrapping_add(1424).cast()) }
    }
    #[doc = "0x594 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_ins_bandw_test_en(self) -> SEL_AG_INS_BANDW_TEST_EN {
        unsafe { <SEL_AG_INS_BANDW_TEST_EN>::from_ptr(self.ptr.wrapping_add(1428).cast()) }
    }
    #[doc = "0x598 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_sw_record_stop_data_limit(self) -> SEL_AG0_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG0_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1432).cast()) }
    }
    #[doc = "0x59c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_sw_record_stop_data_limit(self) -> SEL_AG1_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG1_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1436).cast()) }
    }
    #[doc = "0x5a0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_sw_record_stop_data_limit(self) -> SEL_AG2_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG2_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1440).cast()) }
    }
    #[doc = "0x5a4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_sw_record_stop_data_limit(self) -> SEL_AG3_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG3_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1444).cast()) }
    }
    #[doc = "0x5a8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_sw_record_stop_data_limit(self) -> SEL_AG4_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG4_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1448).cast()) }
    }
    #[doc = "0x5ac - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_sw_record_stop_data_limit(self) -> SEL_AG5_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG5_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1452).cast()) }
    }
    #[doc = "0x5b0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_sw_record_stop_data_limit(self) -> SEL_AG6_SW_RECORD_STOP_DATA_LIMIT {
        unsafe { <SEL_AG6_SW_RECORD_STOP_DATA_LIMIT>::from_ptr(self.ptr.wrapping_add(1456).cast()) }
    }
    #[doc = "0x5b4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_id_mask(self) -> SEL_AG0_ID_MASK {
        unsafe { <SEL_AG0_ID_MASK>::from_ptr(self.ptr.wrapping_add(1460).cast()) }
    }
    #[doc = "0x5b8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_id_mask(self) -> SEL_AG1_ID_MASK {
        unsafe { <SEL_AG1_ID_MASK>::from_ptr(self.ptr.wrapping_add(1464).cast()) }
    }
    #[doc = "0x5bc - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_id_mask(self) -> SEL_AG2_ID_MASK {
        unsafe { <SEL_AG2_ID_MASK>::from_ptr(self.ptr.wrapping_add(1468).cast()) }
    }
    #[doc = "0x5c0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_id_mask(self) -> SEL_AG3_ID_MASK {
        unsafe { <SEL_AG3_ID_MASK>::from_ptr(self.ptr.wrapping_add(1472).cast()) }
    }
    #[doc = "0x5c4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_id_mask(self) -> SEL_AG4_ID_MASK {
        unsafe { <SEL_AG4_ID_MASK>::from_ptr(self.ptr.wrapping_add(1476).cast()) }
    }
    #[doc = "0x5c8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_id_mask(self) -> SEL_AG5_ID_MASK {
        unsafe { <SEL_AG5_ID_MASK>::from_ptr(self.ptr.wrapping_add(1480).cast()) }
    }
    #[doc = "0x5cc - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_id_mask(self) -> SEL_AG6_ID_MASK {
        unsafe { <SEL_AG6_ID_MASK>::from_ptr(self.ptr.wrapping_add(1484).cast()) }
    }
    #[doc = "0x5d0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_id_filter(self) -> SEL_AG0_ID_FILTER {
        unsafe { <SEL_AG0_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1488).cast()) }
    }
    #[doc = "0x5d4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_id_filter(self) -> SEL_AG1_ID_FILTER {
        unsafe { <SEL_AG1_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1492).cast()) }
    }
    #[doc = "0x5d8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_id_filter(self) -> SEL_AG2_ID_FILTER {
        unsafe { <SEL_AG2_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1496).cast()) }
    }
    #[doc = "0x5dc - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_id_filter(self) -> SEL_AG3_ID_FILTER {
        unsafe { <SEL_AG3_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1500).cast()) }
    }
    #[doc = "0x5e0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_id_filter(self) -> SEL_AG4_ID_FILTER {
        unsafe { <SEL_AG4_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1504).cast()) }
    }
    #[doc = "0x5e4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_id_filter(self) -> SEL_AG5_ID_FILTER {
        unsafe { <SEL_AG5_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1508).cast()) }
    }
    #[doc = "0x5e8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_id_filter(self) -> SEL_AG6_ID_FILTER {
        unsafe { <SEL_AG6_ID_FILTER>::from_ptr(self.ptr.wrapping_add(1512).cast()) }
    }
    #[doc = "0x5ec - reserved"]
    #[inline(always)]
    pub const fn sel_ag_bandw_test_en(self) -> SEL_AG_BANDW_TEST_EN {
        unsafe { <SEL_AG_BANDW_TEST_EN>::from_ptr(self.ptr.wrapping_add(1516).cast()) }
    }
    #[doc = "0x5f0 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_bandw_test_stop(self) -> SEL_AG_BANDW_TEST_STOP {
        unsafe { <SEL_AG_BANDW_TEST_STOP>::from_ptr(self.ptr.wrapping_add(1520).cast()) }
    }
    #[doc = "0x5f4 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_bandw_trigger_in_sel(self) -> SEL_AG0_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG0_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1524).cast()) }
    }
    #[doc = "0x5f8 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_bandw_trigger_in_sel(self) -> SEL_AG1_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG1_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1528).cast()) }
    }
    #[doc = "0x5fc - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_bandw_trigger_in_sel(self) -> SEL_AG2_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG2_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1532).cast()) }
    }
    #[doc = "0x600 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_bandw_trigger_in_sel(self) -> SEL_AG3_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG3_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1536).cast()) }
    }
    #[doc = "0x604 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_bandw_trigger_in_sel(self) -> SEL_AG4_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG4_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1540).cast()) }
    }
    #[doc = "0x608 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_bandw_trigger_in_sel(self) -> SEL_AG5_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG5_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1544).cast()) }
    }
    #[doc = "0x60c - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_bandw_trigger_in_sel(self) -> SEL_AG6_BANDW_TRIGGER_IN_SEL {
        unsafe { <SEL_AG6_BANDW_TRIGGER_IN_SEL>::from_ptr(self.ptr.wrapping_add(1548).cast()) }
    }
    #[doc = "0x610 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG0_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG0_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1552).cast())
        }
    }
    #[doc = "0x614 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG1_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG1_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1556).cast())
        }
    }
    #[doc = "0x618 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1560).cast())
        }
    }
    #[doc = "0x61c - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG3_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG3_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1564).cast())
        }
    }
    #[doc = "0x620 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG4_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG4_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1568).cast())
        }
    }
    #[doc = "0x624 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG5_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG5_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1572).cast())
        }
    }
    #[doc = "0x628 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_wr_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG6_WR_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG6_WR_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1576).cast())
        }
    }
    #[doc = "0x62c - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG0_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG0_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1580).cast())
        }
    }
    #[doc = "0x630 - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG1_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG1_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1584).cast())
        }
    }
    #[doc = "0x634 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG2_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG2_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1588).cast())
        }
    }
    #[doc = "0x638 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG3_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG3_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1592).cast())
        }
    }
    #[doc = "0x63c - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG4_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG4_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1596).cast())
        }
    }
    #[doc = "0x640 - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG5_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG5_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1600).cast())
        }
    }
    #[doc = "0x644 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_rd_bandw_cnt_valid_strobe_num(
        self,
    ) -> SEL_AG6_RD_BANDW_CNT_VALID_STROBE_NUM {
        unsafe {
            <SEL_AG6_RD_BANDW_CNT_VALID_STROBE_NUM>::from_ptr(self.ptr.wrapping_add(1604).cast())
        }
    }
    #[doc = "0x648 - reserved"]
    #[inline(always)]
    pub const fn sel_ag0_ins_bandw_time_thr(self) -> SEL_AG0_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG0_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1608).cast()) }
    }
    #[doc = "0x64c - reserved"]
    #[inline(always)]
    pub const fn sel_ag1_ins_bandw_time_thr(self) -> SEL_AG1_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG1_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1612).cast()) }
    }
    #[doc = "0x650 - reserved"]
    #[inline(always)]
    pub const fn sel_ag2_ins_bandw_time_thr(self) -> SEL_AG2_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG2_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1616).cast()) }
    }
    #[doc = "0x654 - reserved"]
    #[inline(always)]
    pub const fn sel_ag3_ins_bandw_time_thr(self) -> SEL_AG3_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG3_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1620).cast()) }
    }
    #[doc = "0x658 - reserved"]
    #[inline(always)]
    pub const fn sel_ag4_ins_bandw_time_thr(self) -> SEL_AG4_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG4_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1624).cast()) }
    }
    #[doc = "0x65c - reserved"]
    #[inline(always)]
    pub const fn sel_ag5_ins_bandw_time_thr(self) -> SEL_AG5_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG5_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1628).cast()) }
    }
    #[doc = "0x660 - reserved"]
    #[inline(always)]
    pub const fn sel_ag6_ins_bandw_time_thr(self) -> SEL_AG6_INS_BANDW_TIME_THR {
        unsafe { <SEL_AG6_INS_BANDW_TIME_THR>::from_ptr(self.ptr.wrapping_add(1632).cast()) }
    }
    #[doc = "0x664 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_int_raw(self) -> SEL_AG_INT_RAW {
        unsafe { <SEL_AG_INT_RAW>::from_ptr(self.ptr.wrapping_add(1636).cast()) }
    }
    #[doc = "0x668 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_int_st(self) -> SEL_AG_INT_ST {
        unsafe { <SEL_AG_INT_ST>::from_ptr(self.ptr.wrapping_add(1640).cast()) }
    }
    #[doc = "0x66c - reserved"]
    #[inline(always)]
    pub const fn sel_ag_int_ena(self) -> SEL_AG_INT_ENA {
        unsafe { <SEL_AG_INT_ENA>::from_ptr(self.ptr.wrapping_add(1644).cast()) }
    }
    #[doc = "0x670 - reserved"]
    #[inline(always)]
    pub const fn sel_ag_int_clr(self) -> SEL_AG_INT_CLR {
        unsafe { <SEL_AG_INT_CLR>::from_ptr(self.ptr.wrapping_add(1648).cast()) }
    }
    #[doc = "0x674 - reserved"]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(1652).cast()) }
    }
}
#[doc = "reserved\n\nRead-write, reset value `0x01`. Fields: [`R`](clk_en::R), [`W`](clk_en::W)."]
pub type CLK_EN = crate::Reg<clk_en::CLK_EN_SPEC>;
#[doc = "reserved"]
pub mod clk_en;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](agent_select::R), [`W`](agent_select::W)."]
pub type AGENT_SELECT = crate::Reg<agent_select::AGENT_SELECT_SPEC>;
#[doc = "reserved"]
pub mod agent_select;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter0::R)."]
pub type SEL_AG0_COUNTER0 = crate::Reg<sel_ag0_counter0::SEL_AG0_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter0::R)."]
pub type SEL_AG1_COUNTER0 = crate::Reg<sel_ag1_counter0::SEL_AG1_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter0::R)."]
pub type SEL_AG2_COUNTER0 = crate::Reg<sel_ag2_counter0::SEL_AG2_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter0::R)."]
pub type SEL_AG3_COUNTER0 = crate::Reg<sel_ag3_counter0::SEL_AG3_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter0::R)."]
pub type SEL_AG4_COUNTER0 = crate::Reg<sel_ag4_counter0::SEL_AG4_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter0::R)."]
pub type SEL_AG5_COUNTER0 = crate::Reg<sel_ag5_counter0::SEL_AG5_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter0::R)."]
pub type SEL_AG6_COUNTER0 = crate::Reg<sel_ag6_counter0::SEL_AG6_COUNTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter1::R)."]
pub type SEL_AG0_COUNTER1 = crate::Reg<sel_ag0_counter1::SEL_AG0_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter1::R)."]
pub type SEL_AG1_COUNTER1 = crate::Reg<sel_ag1_counter1::SEL_AG1_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter1::R)."]
pub type SEL_AG2_COUNTER1 = crate::Reg<sel_ag2_counter1::SEL_AG2_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter1::R)."]
pub type SEL_AG3_COUNTER1 = crate::Reg<sel_ag3_counter1::SEL_AG3_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter1::R)."]
pub type SEL_AG4_COUNTER1 = crate::Reg<sel_ag4_counter1::SEL_AG4_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter1::R)."]
pub type SEL_AG5_COUNTER1 = crate::Reg<sel_ag5_counter1::SEL_AG5_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter1::R)."]
pub type SEL_AG6_COUNTER1 = crate::Reg<sel_ag6_counter1::SEL_AG6_COUNTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter2::R)."]
pub type SEL_AG0_COUNTER2 = crate::Reg<sel_ag0_counter2::SEL_AG0_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter2::R)."]
pub type SEL_AG1_COUNTER2 = crate::Reg<sel_ag1_counter2::SEL_AG1_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter2::R)."]
pub type SEL_AG2_COUNTER2 = crate::Reg<sel_ag2_counter2::SEL_AG2_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter2::R)."]
pub type SEL_AG3_COUNTER2 = crate::Reg<sel_ag3_counter2::SEL_AG3_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter2::R)."]
pub type SEL_AG4_COUNTER2 = crate::Reg<sel_ag4_counter2::SEL_AG4_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter2::R)."]
pub type SEL_AG5_COUNTER2 = crate::Reg<sel_ag5_counter2::SEL_AG5_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter2::R)."]
pub type SEL_AG6_COUNTER2 = crate::Reg<sel_ag6_counter2::SEL_AG6_COUNTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter3::R)."]
pub type SEL_AG0_COUNTER3 = crate::Reg<sel_ag0_counter3::SEL_AG0_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter3::R)."]
pub type SEL_AG1_COUNTER3 = crate::Reg<sel_ag1_counter3::SEL_AG1_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter3::R)."]
pub type SEL_AG2_COUNTER3 = crate::Reg<sel_ag2_counter3::SEL_AG2_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter3::R)."]
pub type SEL_AG3_COUNTER3 = crate::Reg<sel_ag3_counter3::SEL_AG3_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter3::R)."]
pub type SEL_AG4_COUNTER3 = crate::Reg<sel_ag4_counter3::SEL_AG4_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter3::R)."]
pub type SEL_AG5_COUNTER3 = crate::Reg<sel_ag5_counter3::SEL_AG5_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter3::R)."]
pub type SEL_AG6_COUNTER3 = crate::Reg<sel_ag6_counter3::SEL_AG6_COUNTER3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter4::R)."]
pub type SEL_AG0_COUNTER4 = crate::Reg<sel_ag0_counter4::SEL_AG0_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter4::R)."]
pub type SEL_AG1_COUNTER4 = crate::Reg<sel_ag1_counter4::SEL_AG1_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter4::R)."]
pub type SEL_AG2_COUNTER4 = crate::Reg<sel_ag2_counter4::SEL_AG2_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter4::R)."]
pub type SEL_AG3_COUNTER4 = crate::Reg<sel_ag3_counter4::SEL_AG3_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter4::R)."]
pub type SEL_AG4_COUNTER4 = crate::Reg<sel_ag4_counter4::SEL_AG4_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter4::R)."]
pub type SEL_AG5_COUNTER4 = crate::Reg<sel_ag5_counter4::SEL_AG5_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter4::R)."]
pub type SEL_AG6_COUNTER4 = crate::Reg<sel_ag6_counter4::SEL_AG6_COUNTER4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter5::R)."]
pub type SEL_AG0_COUNTER5 = crate::Reg<sel_ag0_counter5::SEL_AG0_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter5::R)."]
pub type SEL_AG1_COUNTER5 = crate::Reg<sel_ag1_counter5::SEL_AG1_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter5::R)."]
pub type SEL_AG2_COUNTER5 = crate::Reg<sel_ag2_counter5::SEL_AG2_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter5::R)."]
pub type SEL_AG3_COUNTER5 = crate::Reg<sel_ag3_counter5::SEL_AG3_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter5::R)."]
pub type SEL_AG4_COUNTER5 = crate::Reg<sel_ag4_counter5::SEL_AG4_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter5::R)."]
pub type SEL_AG5_COUNTER5 = crate::Reg<sel_ag5_counter5::SEL_AG5_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter5::R)."]
pub type SEL_AG6_COUNTER5 = crate::Reg<sel_ag6_counter5::SEL_AG6_COUNTER5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter6::R)."]
pub type SEL_AG0_COUNTER6 = crate::Reg<sel_ag0_counter6::SEL_AG0_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter6::R)."]
pub type SEL_AG1_COUNTER6 = crate::Reg<sel_ag1_counter6::SEL_AG1_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter6::R)."]
pub type SEL_AG2_COUNTER6 = crate::Reg<sel_ag2_counter6::SEL_AG2_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter6::R)."]
pub type SEL_AG3_COUNTER6 = crate::Reg<sel_ag3_counter6::SEL_AG3_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter6::R)."]
pub type SEL_AG4_COUNTER6 = crate::Reg<sel_ag4_counter6::SEL_AG4_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter6::R)."]
pub type SEL_AG5_COUNTER6 = crate::Reg<sel_ag5_counter6::SEL_AG5_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter6::R)."]
pub type SEL_AG6_COUNTER6 = crate::Reg<sel_ag6_counter6::SEL_AG6_COUNTER6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_counter7::R)."]
pub type SEL_AG0_COUNTER7 = crate::Reg<sel_ag0_counter7::SEL_AG0_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_counter7::R)."]
pub type SEL_AG1_COUNTER7 = crate::Reg<sel_ag1_counter7::SEL_AG1_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_counter7::R)."]
pub type SEL_AG2_COUNTER7 = crate::Reg<sel_ag2_counter7::SEL_AG2_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_counter7::R)."]
pub type SEL_AG3_COUNTER7 = crate::Reg<sel_ag3_counter7::SEL_AG3_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_counter7::R)."]
pub type SEL_AG4_COUNTER7 = crate::Reg<sel_ag4_counter7::SEL_AG4_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_counter7::R)."]
pub type SEL_AG5_COUNTER7 = crate::Reg<sel_ag5_counter7::SEL_AG5_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_counter7::R)."]
pub type SEL_AG6_COUNTER7 = crate::Reg<sel_ag6_counter7::SEL_AG6_COUNTER7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_counter7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range0::R)."]
pub type SEL_AG0_RANGE0 = crate::Reg<sel_ag0_range0::SEL_AG0_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range0::R)."]
pub type SEL_AG1_RANGE0 = crate::Reg<sel_ag1_range0::SEL_AG1_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range0::R)."]
pub type SEL_AG2_RANGE0 = crate::Reg<sel_ag2_range0::SEL_AG2_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range0::R)."]
pub type SEL_AG3_RANGE0 = crate::Reg<sel_ag3_range0::SEL_AG3_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range0::R)."]
pub type SEL_AG4_RANGE0 = crate::Reg<sel_ag4_range0::SEL_AG4_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range0::R)."]
pub type SEL_AG5_RANGE0 = crate::Reg<sel_ag5_range0::SEL_AG5_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range0::R)."]
pub type SEL_AG6_RANGE0 = crate::Reg<sel_ag6_range0::SEL_AG6_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range1::R)."]
pub type SEL_AG0_RANGE1 = crate::Reg<sel_ag0_range1::SEL_AG0_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range1::R)."]
pub type SEL_AG1_RANGE1 = crate::Reg<sel_ag1_range1::SEL_AG1_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range1::R)."]
pub type SEL_AG2_RANGE1 = crate::Reg<sel_ag2_range1::SEL_AG2_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range1::R)."]
pub type SEL_AG3_RANGE1 = crate::Reg<sel_ag3_range1::SEL_AG3_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range1::R)."]
pub type SEL_AG4_RANGE1 = crate::Reg<sel_ag4_range1::SEL_AG4_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range1::R)."]
pub type SEL_AG5_RANGE1 = crate::Reg<sel_ag5_range1::SEL_AG5_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range1::R)."]
pub type SEL_AG6_RANGE1 = crate::Reg<sel_ag6_range1::SEL_AG6_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range2::R)."]
pub type SEL_AG0_RANGE2 = crate::Reg<sel_ag0_range2::SEL_AG0_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range2::R)."]
pub type SEL_AG1_RANGE2 = crate::Reg<sel_ag1_range2::SEL_AG1_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range2::R)."]
pub type SEL_AG2_RANGE2 = crate::Reg<sel_ag2_range2::SEL_AG2_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range2::R)."]
pub type SEL_AG3_RANGE2 = crate::Reg<sel_ag3_range2::SEL_AG3_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range2::R)."]
pub type SEL_AG4_RANGE2 = crate::Reg<sel_ag4_range2::SEL_AG4_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range2::R)."]
pub type SEL_AG5_RANGE2 = crate::Reg<sel_ag5_range2::SEL_AG5_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range2::R)."]
pub type SEL_AG6_RANGE2 = crate::Reg<sel_ag6_range2::SEL_AG6_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range3::R)."]
pub type SEL_AG0_RANGE3 = crate::Reg<sel_ag0_range3::SEL_AG0_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range3::R)."]
pub type SEL_AG1_RANGE3 = crate::Reg<sel_ag1_range3::SEL_AG1_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range3::R)."]
pub type SEL_AG2_RANGE3 = crate::Reg<sel_ag2_range3::SEL_AG2_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range3::R)."]
pub type SEL_AG3_RANGE3 = crate::Reg<sel_ag3_range3::SEL_AG3_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range3::R)."]
pub type SEL_AG4_RANGE3 = crate::Reg<sel_ag4_range3::SEL_AG4_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range3::R)."]
pub type SEL_AG5_RANGE3 = crate::Reg<sel_ag5_range3::SEL_AG5_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range3::R)."]
pub type SEL_AG6_RANGE3 = crate::Reg<sel_ag6_range3::SEL_AG6_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range4::R)."]
pub type SEL_AG0_RANGE4 = crate::Reg<sel_ag0_range4::SEL_AG0_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range4::R)."]
pub type SEL_AG1_RANGE4 = crate::Reg<sel_ag1_range4::SEL_AG1_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range4::R)."]
pub type SEL_AG2_RANGE4 = crate::Reg<sel_ag2_range4::SEL_AG2_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range4::R)."]
pub type SEL_AG3_RANGE4 = crate::Reg<sel_ag3_range4::SEL_AG3_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range4::R)."]
pub type SEL_AG4_RANGE4 = crate::Reg<sel_ag4_range4::SEL_AG4_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range4::R)."]
pub type SEL_AG5_RANGE4 = crate::Reg<sel_ag5_range4::SEL_AG5_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range4::R)."]
pub type SEL_AG6_RANGE4 = crate::Reg<sel_ag6_range4::SEL_AG6_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range4;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range5::R)."]
pub type SEL_AG0_RANGE5 = crate::Reg<sel_ag0_range5::SEL_AG0_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range5::R)."]
pub type SEL_AG1_RANGE5 = crate::Reg<sel_ag1_range5::SEL_AG1_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range5::R)."]
pub type SEL_AG2_RANGE5 = crate::Reg<sel_ag2_range5::SEL_AG2_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range5::R)."]
pub type SEL_AG3_RANGE5 = crate::Reg<sel_ag3_range5::SEL_AG3_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range5::R)."]
pub type SEL_AG4_RANGE5 = crate::Reg<sel_ag4_range5::SEL_AG4_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range5::R)."]
pub type SEL_AG5_RANGE5 = crate::Reg<sel_ag5_range5::SEL_AG5_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range5::R)."]
pub type SEL_AG6_RANGE5 = crate::Reg<sel_ag6_range5::SEL_AG6_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range5;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range6::R)."]
pub type SEL_AG0_RANGE6 = crate::Reg<sel_ag0_range6::SEL_AG0_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range6::R)."]
pub type SEL_AG1_RANGE6 = crate::Reg<sel_ag1_range6::SEL_AG1_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range6::R)."]
pub type SEL_AG2_RANGE6 = crate::Reg<sel_ag2_range6::SEL_AG2_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range6::R)."]
pub type SEL_AG3_RANGE6 = crate::Reg<sel_ag3_range6::SEL_AG3_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range6::R)."]
pub type SEL_AG4_RANGE6 = crate::Reg<sel_ag4_range6::SEL_AG4_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range6::R)."]
pub type SEL_AG5_RANGE6 = crate::Reg<sel_ag5_range6::SEL_AG5_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range6::R)."]
pub type SEL_AG6_RANGE6 = crate::Reg<sel_ag6_range6::SEL_AG6_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range6;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_range7::R)."]
pub type SEL_AG0_RANGE7 = crate::Reg<sel_ag0_range7::SEL_AG0_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_range7::R)."]
pub type SEL_AG1_RANGE7 = crate::Reg<sel_ag1_range7::SEL_AG1_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_range7::R)."]
pub type SEL_AG2_RANGE7 = crate::Reg<sel_ag2_range7::SEL_AG2_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_range7::R)."]
pub type SEL_AG3_RANGE7 = crate::Reg<sel_ag3_range7::SEL_AG3_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_range7::R)."]
pub type SEL_AG4_RANGE7 = crate::Reg<sel_ag4_range7::SEL_AG4_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_range7::R)."]
pub type SEL_AG5_RANGE7 = crate::Reg<sel_ag5_range7::SEL_AG5_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_range7::R)."]
pub type SEL_AG6_RANGE7 = crate::Reg<sel_ag6_range7::SEL_AG6_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_range7;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_rd_axi_info_record0::R)."]
pub type SEL_AG0_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag0_rd_axi_info_record0::SEL_AG0_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_rd_axi_info_record0::R)."]
pub type SEL_AG1_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag1_rd_axi_info_record0::SEL_AG1_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_rd_axi_info_record0::R)."]
pub type SEL_AG2_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag2_rd_axi_info_record0::SEL_AG2_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_rd_axi_info_record0::R)."]
pub type SEL_AG3_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag3_rd_axi_info_record0::SEL_AG3_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_rd_axi_info_record0::R)."]
pub type SEL_AG4_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag4_rd_axi_info_record0::SEL_AG4_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_rd_axi_info_record0::R)."]
pub type SEL_AG5_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag5_rd_axi_info_record0::SEL_AG5_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_rd_axi_info_record0::R)."]
pub type SEL_AG6_RD_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag6_rd_axi_info_record0::SEL_AG6_RD_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_rd_axi_info_record1::R)."]
pub type SEL_AG0_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag0_rd_axi_info_record1::SEL_AG0_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_rd_axi_info_record1::R)."]
pub type SEL_AG1_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag1_rd_axi_info_record1::SEL_AG1_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_rd_axi_info_record1::R)."]
pub type SEL_AG2_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag2_rd_axi_info_record1::SEL_AG2_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_rd_axi_info_record1::R)."]
pub type SEL_AG3_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag3_rd_axi_info_record1::SEL_AG3_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_rd_axi_info_record1::R)."]
pub type SEL_AG4_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag4_rd_axi_info_record1::SEL_AG4_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_rd_axi_info_record1::R)."]
pub type SEL_AG5_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag5_rd_axi_info_record1::SEL_AG5_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_rd_axi_info_record1::R)."]
pub type SEL_AG6_RD_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag6_rd_axi_info_record1::SEL_AG6_RD_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_rd_axi_info_record2::R)."]
pub type SEL_AG0_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag0_rd_axi_info_record2::SEL_AG0_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_rd_axi_info_record2::R)."]
pub type SEL_AG1_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag1_rd_axi_info_record2::SEL_AG1_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_rd_axi_info_record2::R)."]
pub type SEL_AG2_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag2_rd_axi_info_record2::SEL_AG2_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_rd_axi_info_record2::R)."]
pub type SEL_AG3_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag3_rd_axi_info_record2::SEL_AG3_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_rd_axi_info_record2::R)."]
pub type SEL_AG4_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag4_rd_axi_info_record2::SEL_AG4_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_rd_axi_info_record2::R)."]
pub type SEL_AG5_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag5_rd_axi_info_record2::SEL_AG5_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_rd_axi_info_record2::R)."]
pub type SEL_AG6_RD_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag6_rd_axi_info_record2::SEL_AG6_RD_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_rd_axi_info_record3::R)."]
pub type SEL_AG0_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag0_rd_axi_info_record3::SEL_AG0_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_rd_axi_info_record3::R)."]
pub type SEL_AG1_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag1_rd_axi_info_record3::SEL_AG1_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_rd_axi_info_record3::R)."]
pub type SEL_AG2_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag2_rd_axi_info_record3::SEL_AG2_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_rd_axi_info_record3::R)."]
pub type SEL_AG3_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag3_rd_axi_info_record3::SEL_AG3_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_rd_axi_info_record3::R)."]
pub type SEL_AG4_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag4_rd_axi_info_record3::SEL_AG4_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_rd_axi_info_record3::R)."]
pub type SEL_AG5_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag5_rd_axi_info_record3::SEL_AG5_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_rd_axi_info_record3::R)."]
pub type SEL_AG6_RD_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag6_rd_axi_info_record3::SEL_AG6_RD_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_wr_axi_info_record0::R)."]
pub type SEL_AG0_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag0_wr_axi_info_record0::SEL_AG0_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_wr_axi_info_record0::R)."]
pub type SEL_AG1_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag1_wr_axi_info_record0::SEL_AG1_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_wr_axi_info_record0::R)."]
pub type SEL_AG2_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag2_wr_axi_info_record0::SEL_AG2_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_wr_axi_info_record0::R)."]
pub type SEL_AG3_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag3_wr_axi_info_record0::SEL_AG3_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_wr_axi_info_record0::R)."]
pub type SEL_AG4_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag4_wr_axi_info_record0::SEL_AG4_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_wr_axi_info_record0::R)."]
pub type SEL_AG5_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag5_wr_axi_info_record0::SEL_AG5_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_wr_axi_info_record0::R)."]
pub type SEL_AG6_WR_AXI_INFO_RECORD0 =
    crate::Reg<sel_ag6_wr_axi_info_record0::SEL_AG6_WR_AXI_INFO_RECORD0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_axi_info_record0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_wr_axi_info_record1::R)."]
pub type SEL_AG0_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag0_wr_axi_info_record1::SEL_AG0_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_wr_axi_info_record1::R)."]
pub type SEL_AG1_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag1_wr_axi_info_record1::SEL_AG1_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_wr_axi_info_record1::R)."]
pub type SEL_AG2_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag2_wr_axi_info_record1::SEL_AG2_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_wr_axi_info_record1::R)."]
pub type SEL_AG3_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag3_wr_axi_info_record1::SEL_AG3_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_wr_axi_info_record1::R)."]
pub type SEL_AG4_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag4_wr_axi_info_record1::SEL_AG4_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_wr_axi_info_record1::R)."]
pub type SEL_AG5_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag5_wr_axi_info_record1::SEL_AG5_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_wr_axi_info_record1::R)."]
pub type SEL_AG6_WR_AXI_INFO_RECORD1 =
    crate::Reg<sel_ag6_wr_axi_info_record1::SEL_AG6_WR_AXI_INFO_RECORD1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_axi_info_record1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_wr_axi_info_record2::R)."]
pub type SEL_AG0_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag0_wr_axi_info_record2::SEL_AG0_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_wr_axi_info_record2::R)."]
pub type SEL_AG1_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag1_wr_axi_info_record2::SEL_AG1_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_wr_axi_info_record2::R)."]
pub type SEL_AG2_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag2_wr_axi_info_record2::SEL_AG2_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_wr_axi_info_record2::R)."]
pub type SEL_AG3_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag3_wr_axi_info_record2::SEL_AG3_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_wr_axi_info_record2::R)."]
pub type SEL_AG4_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag4_wr_axi_info_record2::SEL_AG4_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_wr_axi_info_record2::R)."]
pub type SEL_AG5_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag5_wr_axi_info_record2::SEL_AG5_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_wr_axi_info_record2::R)."]
pub type SEL_AG6_WR_AXI_INFO_RECORD2 =
    crate::Reg<sel_ag6_wr_axi_info_record2::SEL_AG6_WR_AXI_INFO_RECORD2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_axi_info_record2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_wr_axi_info_record3::R)."]
pub type SEL_AG0_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag0_wr_axi_info_record3::SEL_AG0_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_wr_axi_info_record3::R)."]
pub type SEL_AG1_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag1_wr_axi_info_record3::SEL_AG1_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_wr_axi_info_record3::R)."]
pub type SEL_AG2_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag2_wr_axi_info_record3::SEL_AG2_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_wr_axi_info_record3::R)."]
pub type SEL_AG3_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag3_wr_axi_info_record3::SEL_AG3_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_wr_axi_info_record3::R)."]
pub type SEL_AG4_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag4_wr_axi_info_record3::SEL_AG4_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_wr_axi_info_record3::R)."]
pub type SEL_AG5_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag5_wr_axi_info_record3::SEL_AG5_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_wr_axi_info_record3::R)."]
pub type SEL_AG6_WR_AXI_INFO_RECORD3 =
    crate::Reg<sel_ag6_wr_axi_info_record3::SEL_AG6_WR_AXI_INFO_RECORD3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_axi_info_record3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_ins_bandw_data0::R)."]
pub type SEL_AG0_INS_BANDW_DATA0 =
    crate::Reg<sel_ag0_ins_bandw_data0::SEL_AG0_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_ins_bandw_data0::R)."]
pub type SEL_AG1_INS_BANDW_DATA0 =
    crate::Reg<sel_ag1_ins_bandw_data0::SEL_AG1_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_ins_bandw_data0::R)."]
pub type SEL_AG2_INS_BANDW_DATA0 =
    crate::Reg<sel_ag2_ins_bandw_data0::SEL_AG2_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_ins_bandw_data0::R)."]
pub type SEL_AG3_INS_BANDW_DATA0 =
    crate::Reg<sel_ag3_ins_bandw_data0::SEL_AG3_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_ins_bandw_data0::R)."]
pub type SEL_AG4_INS_BANDW_DATA0 =
    crate::Reg<sel_ag4_ins_bandw_data0::SEL_AG4_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_ins_bandw_data0::R)."]
pub type SEL_AG5_INS_BANDW_DATA0 =
    crate::Reg<sel_ag5_ins_bandw_data0::SEL_AG5_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_ins_bandw_data0::R)."]
pub type SEL_AG6_INS_BANDW_DATA0 =
    crate::Reg<sel_ag6_ins_bandw_data0::SEL_AG6_INS_BANDW_DATA0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_ins_bandw_data0;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_ins_bandw_data1::R)."]
pub type SEL_AG0_INS_BANDW_DATA1 =
    crate::Reg<sel_ag0_ins_bandw_data1::SEL_AG0_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_ins_bandw_data1::R)."]
pub type SEL_AG1_INS_BANDW_DATA1 =
    crate::Reg<sel_ag1_ins_bandw_data1::SEL_AG1_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_ins_bandw_data1::R)."]
pub type SEL_AG2_INS_BANDW_DATA1 =
    crate::Reg<sel_ag2_ins_bandw_data1::SEL_AG2_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_ins_bandw_data1::R)."]
pub type SEL_AG3_INS_BANDW_DATA1 =
    crate::Reg<sel_ag3_ins_bandw_data1::SEL_AG3_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_ins_bandw_data1::R)."]
pub type SEL_AG4_INS_BANDW_DATA1 =
    crate::Reg<sel_ag4_ins_bandw_data1::SEL_AG4_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_ins_bandw_data1::R)."]
pub type SEL_AG5_INS_BANDW_DATA1 =
    crate::Reg<sel_ag5_ins_bandw_data1::SEL_AG5_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_ins_bandw_data1::R)."]
pub type SEL_AG6_INS_BANDW_DATA1 =
    crate::Reg<sel_ag6_ins_bandw_data1::SEL_AG6_INS_BANDW_DATA1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_ins_bandw_data1;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_ins_bandw_data2::R)."]
pub type SEL_AG0_INS_BANDW_DATA2 =
    crate::Reg<sel_ag0_ins_bandw_data2::SEL_AG0_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_ins_bandw_data2::R)."]
pub type SEL_AG1_INS_BANDW_DATA2 =
    crate::Reg<sel_ag1_ins_bandw_data2::SEL_AG1_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_ins_bandw_data2::R)."]
pub type SEL_AG2_INS_BANDW_DATA2 =
    crate::Reg<sel_ag2_ins_bandw_data2::SEL_AG2_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_ins_bandw_data2::R)."]
pub type SEL_AG3_INS_BANDW_DATA2 =
    crate::Reg<sel_ag3_ins_bandw_data2::SEL_AG3_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_ins_bandw_data2::R)."]
pub type SEL_AG4_INS_BANDW_DATA2 =
    crate::Reg<sel_ag4_ins_bandw_data2::SEL_AG4_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_ins_bandw_data2::R)."]
pub type SEL_AG5_INS_BANDW_DATA2 =
    crate::Reg<sel_ag5_ins_bandw_data2::SEL_AG5_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_ins_bandw_data2::R)."]
pub type SEL_AG6_INS_BANDW_DATA2 =
    crate::Reg<sel_ag6_ins_bandw_data2::SEL_AG6_INS_BANDW_DATA2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_ins_bandw_data2;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag0_ins_bandw_data3::R)."]
pub type SEL_AG0_INS_BANDW_DATA3 =
    crate::Reg<sel_ag0_ins_bandw_data3::SEL_AG0_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag1_ins_bandw_data3::R)."]
pub type SEL_AG1_INS_BANDW_DATA3 =
    crate::Reg<sel_ag1_ins_bandw_data3::SEL_AG1_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag2_ins_bandw_data3::R)."]
pub type SEL_AG2_INS_BANDW_DATA3 =
    crate::Reg<sel_ag2_ins_bandw_data3::SEL_AG2_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag3_ins_bandw_data3::R)."]
pub type SEL_AG3_INS_BANDW_DATA3 =
    crate::Reg<sel_ag3_ins_bandw_data3::SEL_AG3_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag4_ins_bandw_data3::R)."]
pub type SEL_AG4_INS_BANDW_DATA3 =
    crate::Reg<sel_ag4_ins_bandw_data3::SEL_AG4_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag5_ins_bandw_data3::R)."]
pub type SEL_AG5_INS_BANDW_DATA3 =
    crate::Reg<sel_ag5_ins_bandw_data3::SEL_AG5_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_ins_bandw_data3;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag6_ins_bandw_data3::R)."]
pub type SEL_AG6_INS_BANDW_DATA3 =
    crate::Reg<sel_ag6_ins_bandw_data3::SEL_AG6_INS_BANDW_DATA3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_ins_bandw_data3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range0::R), [`W`](sel_ag0_metric_range0::W)."]
pub type SEL_AG0_METRIC_RANGE0 = crate::Reg<sel_ag0_metric_range0::SEL_AG0_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range0::R), [`W`](sel_ag1_metric_range0::W)."]
pub type SEL_AG1_METRIC_RANGE0 = crate::Reg<sel_ag1_metric_range0::SEL_AG1_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range0::R), [`W`](sel_ag2_metric_range0::W)."]
pub type SEL_AG2_METRIC_RANGE0 = crate::Reg<sel_ag2_metric_range0::SEL_AG2_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range0::R), [`W`](sel_ag3_metric_range0::W)."]
pub type SEL_AG3_METRIC_RANGE0 = crate::Reg<sel_ag3_metric_range0::SEL_AG3_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range0::R), [`W`](sel_ag4_metric_range0::W)."]
pub type SEL_AG4_METRIC_RANGE0 = crate::Reg<sel_ag4_metric_range0::SEL_AG4_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range0::R), [`W`](sel_ag5_metric_range0::W)."]
pub type SEL_AG5_METRIC_RANGE0 = crate::Reg<sel_ag5_metric_range0::SEL_AG5_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range0::R), [`W`](sel_ag6_metric_range0::W)."]
pub type SEL_AG6_METRIC_RANGE0 = crate::Reg<sel_ag6_metric_range0::SEL_AG6_METRIC_RANGE0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range1::R), [`W`](sel_ag0_metric_range1::W)."]
pub type SEL_AG0_METRIC_RANGE1 = crate::Reg<sel_ag0_metric_range1::SEL_AG0_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range1::R), [`W`](sel_ag1_metric_range1::W)."]
pub type SEL_AG1_METRIC_RANGE1 = crate::Reg<sel_ag1_metric_range1::SEL_AG1_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range1::R), [`W`](sel_ag2_metric_range1::W)."]
pub type SEL_AG2_METRIC_RANGE1 = crate::Reg<sel_ag2_metric_range1::SEL_AG2_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range1::R), [`W`](sel_ag3_metric_range1::W)."]
pub type SEL_AG3_METRIC_RANGE1 = crate::Reg<sel_ag3_metric_range1::SEL_AG3_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range1::R), [`W`](sel_ag4_metric_range1::W)."]
pub type SEL_AG4_METRIC_RANGE1 = crate::Reg<sel_ag4_metric_range1::SEL_AG4_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range1::R), [`W`](sel_ag5_metric_range1::W)."]
pub type SEL_AG5_METRIC_RANGE1 = crate::Reg<sel_ag5_metric_range1::SEL_AG5_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range1::R), [`W`](sel_ag6_metric_range1::W)."]
pub type SEL_AG6_METRIC_RANGE1 = crate::Reg<sel_ag6_metric_range1::SEL_AG6_METRIC_RANGE1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range2::R), [`W`](sel_ag0_metric_range2::W)."]
pub type SEL_AG0_METRIC_RANGE2 = crate::Reg<sel_ag0_metric_range2::SEL_AG0_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range2::R), [`W`](sel_ag1_metric_range2::W)."]
pub type SEL_AG1_METRIC_RANGE2 = crate::Reg<sel_ag1_metric_range2::SEL_AG1_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range2::R), [`W`](sel_ag2_metric_range2::W)."]
pub type SEL_AG2_METRIC_RANGE2 = crate::Reg<sel_ag2_metric_range2::SEL_AG2_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range2::R), [`W`](sel_ag3_metric_range2::W)."]
pub type SEL_AG3_METRIC_RANGE2 = crate::Reg<sel_ag3_metric_range2::SEL_AG3_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range2::R), [`W`](sel_ag4_metric_range2::W)."]
pub type SEL_AG4_METRIC_RANGE2 = crate::Reg<sel_ag4_metric_range2::SEL_AG4_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range2::R), [`W`](sel_ag5_metric_range2::W)."]
pub type SEL_AG5_METRIC_RANGE2 = crate::Reg<sel_ag5_metric_range2::SEL_AG5_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range2::R), [`W`](sel_ag6_metric_range2::W)."]
pub type SEL_AG6_METRIC_RANGE2 = crate::Reg<sel_ag6_metric_range2::SEL_AG6_METRIC_RANGE2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range3::R), [`W`](sel_ag0_metric_range3::W)."]
pub type SEL_AG0_METRIC_RANGE3 = crate::Reg<sel_ag0_metric_range3::SEL_AG0_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range3::R), [`W`](sel_ag1_metric_range3::W)."]
pub type SEL_AG1_METRIC_RANGE3 = crate::Reg<sel_ag1_metric_range3::SEL_AG1_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range3::R), [`W`](sel_ag2_metric_range3::W)."]
pub type SEL_AG2_METRIC_RANGE3 = crate::Reg<sel_ag2_metric_range3::SEL_AG2_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range3::R), [`W`](sel_ag3_metric_range3::W)."]
pub type SEL_AG3_METRIC_RANGE3 = crate::Reg<sel_ag3_metric_range3::SEL_AG3_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range3::R), [`W`](sel_ag4_metric_range3::W)."]
pub type SEL_AG4_METRIC_RANGE3 = crate::Reg<sel_ag4_metric_range3::SEL_AG4_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range3::R), [`W`](sel_ag5_metric_range3::W)."]
pub type SEL_AG5_METRIC_RANGE3 = crate::Reg<sel_ag5_metric_range3::SEL_AG5_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range3::R), [`W`](sel_ag6_metric_range3::W)."]
pub type SEL_AG6_METRIC_RANGE3 = crate::Reg<sel_ag6_metric_range3::SEL_AG6_METRIC_RANGE3_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range3;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range4::R), [`W`](sel_ag0_metric_range4::W)."]
pub type SEL_AG0_METRIC_RANGE4 = crate::Reg<sel_ag0_metric_range4::SEL_AG0_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range4::R), [`W`](sel_ag1_metric_range4::W)."]
pub type SEL_AG1_METRIC_RANGE4 = crate::Reg<sel_ag1_metric_range4::SEL_AG1_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range4::R), [`W`](sel_ag2_metric_range4::W)."]
pub type SEL_AG2_METRIC_RANGE4 = crate::Reg<sel_ag2_metric_range4::SEL_AG2_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range4::R), [`W`](sel_ag3_metric_range4::W)."]
pub type SEL_AG3_METRIC_RANGE4 = crate::Reg<sel_ag3_metric_range4::SEL_AG3_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range4::R), [`W`](sel_ag4_metric_range4::W)."]
pub type SEL_AG4_METRIC_RANGE4 = crate::Reg<sel_ag4_metric_range4::SEL_AG4_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range4::R), [`W`](sel_ag5_metric_range4::W)."]
pub type SEL_AG5_METRIC_RANGE4 = crate::Reg<sel_ag5_metric_range4::SEL_AG5_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range4::R), [`W`](sel_ag6_metric_range4::W)."]
pub type SEL_AG6_METRIC_RANGE4 = crate::Reg<sel_ag6_metric_range4::SEL_AG6_METRIC_RANGE4_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range4;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range5::R), [`W`](sel_ag0_metric_range5::W)."]
pub type SEL_AG0_METRIC_RANGE5 = crate::Reg<sel_ag0_metric_range5::SEL_AG0_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range5::R), [`W`](sel_ag1_metric_range5::W)."]
pub type SEL_AG1_METRIC_RANGE5 = crate::Reg<sel_ag1_metric_range5::SEL_AG1_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range5::R), [`W`](sel_ag2_metric_range5::W)."]
pub type SEL_AG2_METRIC_RANGE5 = crate::Reg<sel_ag2_metric_range5::SEL_AG2_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range5::R), [`W`](sel_ag3_metric_range5::W)."]
pub type SEL_AG3_METRIC_RANGE5 = crate::Reg<sel_ag3_metric_range5::SEL_AG3_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range5::R), [`W`](sel_ag4_metric_range5::W)."]
pub type SEL_AG4_METRIC_RANGE5 = crate::Reg<sel_ag4_metric_range5::SEL_AG4_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range5::R), [`W`](sel_ag5_metric_range5::W)."]
pub type SEL_AG5_METRIC_RANGE5 = crate::Reg<sel_ag5_metric_range5::SEL_AG5_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range5::R), [`W`](sel_ag6_metric_range5::W)."]
pub type SEL_AG6_METRIC_RANGE5 = crate::Reg<sel_ag6_metric_range5::SEL_AG6_METRIC_RANGE5_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range5;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range6::R), [`W`](sel_ag0_metric_range6::W)."]
pub type SEL_AG0_METRIC_RANGE6 = crate::Reg<sel_ag0_metric_range6::SEL_AG0_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range6::R), [`W`](sel_ag1_metric_range6::W)."]
pub type SEL_AG1_METRIC_RANGE6 = crate::Reg<sel_ag1_metric_range6::SEL_AG1_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range6::R), [`W`](sel_ag2_metric_range6::W)."]
pub type SEL_AG2_METRIC_RANGE6 = crate::Reg<sel_ag2_metric_range6::SEL_AG2_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range6::R), [`W`](sel_ag3_metric_range6::W)."]
pub type SEL_AG3_METRIC_RANGE6 = crate::Reg<sel_ag3_metric_range6::SEL_AG3_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range6::R), [`W`](sel_ag4_metric_range6::W)."]
pub type SEL_AG4_METRIC_RANGE6 = crate::Reg<sel_ag4_metric_range6::SEL_AG4_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range6::R), [`W`](sel_ag5_metric_range6::W)."]
pub type SEL_AG5_METRIC_RANGE6 = crate::Reg<sel_ag5_metric_range6::SEL_AG5_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range6::R), [`W`](sel_ag6_metric_range6::W)."]
pub type SEL_AG6_METRIC_RANGE6 = crate::Reg<sel_ag6_metric_range6::SEL_AG6_METRIC_RANGE6_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range6;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_range7::R), [`W`](sel_ag0_metric_range7::W)."]
pub type SEL_AG0_METRIC_RANGE7 = crate::Reg<sel_ag0_metric_range7::SEL_AG0_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_range7::R), [`W`](sel_ag1_metric_range7::W)."]
pub type SEL_AG1_METRIC_RANGE7 = crate::Reg<sel_ag1_metric_range7::SEL_AG1_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_range7::R), [`W`](sel_ag2_metric_range7::W)."]
pub type SEL_AG2_METRIC_RANGE7 = crate::Reg<sel_ag2_metric_range7::SEL_AG2_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_range7::R), [`W`](sel_ag3_metric_range7::W)."]
pub type SEL_AG3_METRIC_RANGE7 = crate::Reg<sel_ag3_metric_range7::SEL_AG3_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_range7::R), [`W`](sel_ag4_metric_range7::W)."]
pub type SEL_AG4_METRIC_RANGE7 = crate::Reg<sel_ag4_metric_range7::SEL_AG4_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_range7::R), [`W`](sel_ag5_metric_range7::W)."]
pub type SEL_AG5_METRIC_RANGE7 = crate::Reg<sel_ag5_metric_range7::SEL_AG5_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_range7::R), [`W`](sel_ag6_metric_range7::W)."]
pub type SEL_AG6_METRIC_RANGE7 = crate::Reg<sel_ag6_metric_range7::SEL_AG6_METRIC_RANGE7_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_range7;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_mask0::R), [`W`](sel_ag0_rd_addr_mask0::W)."]
pub type SEL_AG0_RD_ADDR_MASK0 = crate::Reg<sel_ag0_rd_addr_mask0::SEL_AG0_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_mask0::R), [`W`](sel_ag1_rd_addr_mask0::W)."]
pub type SEL_AG1_RD_ADDR_MASK0 = crate::Reg<sel_ag1_rd_addr_mask0::SEL_AG1_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_mask0::R), [`W`](sel_ag2_rd_addr_mask0::W)."]
pub type SEL_AG2_RD_ADDR_MASK0 = crate::Reg<sel_ag2_rd_addr_mask0::SEL_AG2_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_mask0::R), [`W`](sel_ag3_rd_addr_mask0::W)."]
pub type SEL_AG3_RD_ADDR_MASK0 = crate::Reg<sel_ag3_rd_addr_mask0::SEL_AG3_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_mask0::R), [`W`](sel_ag4_rd_addr_mask0::W)."]
pub type SEL_AG4_RD_ADDR_MASK0 = crate::Reg<sel_ag4_rd_addr_mask0::SEL_AG4_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_mask0::R), [`W`](sel_ag5_rd_addr_mask0::W)."]
pub type SEL_AG5_RD_ADDR_MASK0 = crate::Reg<sel_ag5_rd_addr_mask0::SEL_AG5_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_mask0::R), [`W`](sel_ag6_rd_addr_mask0::W)."]
pub type SEL_AG6_RD_ADDR_MASK0 = crate::Reg<sel_ag6_rd_addr_mask0::SEL_AG6_RD_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_mask1::R), [`W`](sel_ag0_rd_addr_mask1::W)."]
pub type SEL_AG0_RD_ADDR_MASK1 = crate::Reg<sel_ag0_rd_addr_mask1::SEL_AG0_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_mask1::R), [`W`](sel_ag1_rd_addr_mask1::W)."]
pub type SEL_AG1_RD_ADDR_MASK1 = crate::Reg<sel_ag1_rd_addr_mask1::SEL_AG1_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_mask1::R), [`W`](sel_ag2_rd_addr_mask1::W)."]
pub type SEL_AG2_RD_ADDR_MASK1 = crate::Reg<sel_ag2_rd_addr_mask1::SEL_AG2_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_mask1::R), [`W`](sel_ag3_rd_addr_mask1::W)."]
pub type SEL_AG3_RD_ADDR_MASK1 = crate::Reg<sel_ag3_rd_addr_mask1::SEL_AG3_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_mask1::R), [`W`](sel_ag4_rd_addr_mask1::W)."]
pub type SEL_AG4_RD_ADDR_MASK1 = crate::Reg<sel_ag4_rd_addr_mask1::SEL_AG4_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_mask1::R), [`W`](sel_ag5_rd_addr_mask1::W)."]
pub type SEL_AG5_RD_ADDR_MASK1 = crate::Reg<sel_ag5_rd_addr_mask1::SEL_AG5_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_mask1::R), [`W`](sel_ag6_rd_addr_mask1::W)."]
pub type SEL_AG6_RD_ADDR_MASK1 = crate::Reg<sel_ag6_rd_addr_mask1::SEL_AG6_RD_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_mask2::R), [`W`](sel_ag0_rd_addr_mask2::W)."]
pub type SEL_AG0_RD_ADDR_MASK2 = crate::Reg<sel_ag0_rd_addr_mask2::SEL_AG0_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_mask2::R), [`W`](sel_ag1_rd_addr_mask2::W)."]
pub type SEL_AG1_RD_ADDR_MASK2 = crate::Reg<sel_ag1_rd_addr_mask2::SEL_AG1_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_mask2::R), [`W`](sel_ag2_rd_addr_mask2::W)."]
pub type SEL_AG2_RD_ADDR_MASK2 = crate::Reg<sel_ag2_rd_addr_mask2::SEL_AG2_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_mask2::R), [`W`](sel_ag3_rd_addr_mask2::W)."]
pub type SEL_AG3_RD_ADDR_MASK2 = crate::Reg<sel_ag3_rd_addr_mask2::SEL_AG3_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_mask2::R), [`W`](sel_ag4_rd_addr_mask2::W)."]
pub type SEL_AG4_RD_ADDR_MASK2 = crate::Reg<sel_ag4_rd_addr_mask2::SEL_AG4_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_mask2::R), [`W`](sel_ag5_rd_addr_mask2::W)."]
pub type SEL_AG5_RD_ADDR_MASK2 = crate::Reg<sel_ag5_rd_addr_mask2::SEL_AG5_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_mask2::R), [`W`](sel_ag6_rd_addr_mask2::W)."]
pub type SEL_AG6_RD_ADDR_MASK2 = crate::Reg<sel_ag6_rd_addr_mask2::SEL_AG6_RD_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_mask0::R), [`W`](sel_ag0_wr_addr_mask0::W)."]
pub type SEL_AG0_WR_ADDR_MASK0 = crate::Reg<sel_ag0_wr_addr_mask0::SEL_AG0_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_mask0::R), [`W`](sel_ag1_wr_addr_mask0::W)."]
pub type SEL_AG1_WR_ADDR_MASK0 = crate::Reg<sel_ag1_wr_addr_mask0::SEL_AG1_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_mask0::R), [`W`](sel_ag2_wr_addr_mask0::W)."]
pub type SEL_AG2_WR_ADDR_MASK0 = crate::Reg<sel_ag2_wr_addr_mask0::SEL_AG2_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_mask0::R), [`W`](sel_ag3_wr_addr_mask0::W)."]
pub type SEL_AG3_WR_ADDR_MASK0 = crate::Reg<sel_ag3_wr_addr_mask0::SEL_AG3_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_mask0::R), [`W`](sel_ag4_wr_addr_mask0::W)."]
pub type SEL_AG4_WR_ADDR_MASK0 = crate::Reg<sel_ag4_wr_addr_mask0::SEL_AG4_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_mask0::R), [`W`](sel_ag5_wr_addr_mask0::W)."]
pub type SEL_AG5_WR_ADDR_MASK0 = crate::Reg<sel_ag5_wr_addr_mask0::SEL_AG5_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_mask0::R), [`W`](sel_ag6_wr_addr_mask0::W)."]
pub type SEL_AG6_WR_ADDR_MASK0 = crate::Reg<sel_ag6_wr_addr_mask0::SEL_AG6_WR_ADDR_MASK0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_mask0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_mask1::R), [`W`](sel_ag0_wr_addr_mask1::W)."]
pub type SEL_AG0_WR_ADDR_MASK1 = crate::Reg<sel_ag0_wr_addr_mask1::SEL_AG0_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_mask1::R), [`W`](sel_ag1_wr_addr_mask1::W)."]
pub type SEL_AG1_WR_ADDR_MASK1 = crate::Reg<sel_ag1_wr_addr_mask1::SEL_AG1_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_mask1::R), [`W`](sel_ag2_wr_addr_mask1::W)."]
pub type SEL_AG2_WR_ADDR_MASK1 = crate::Reg<sel_ag2_wr_addr_mask1::SEL_AG2_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_mask1::R), [`W`](sel_ag3_wr_addr_mask1::W)."]
pub type SEL_AG3_WR_ADDR_MASK1 = crate::Reg<sel_ag3_wr_addr_mask1::SEL_AG3_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_mask1::R), [`W`](sel_ag4_wr_addr_mask1::W)."]
pub type SEL_AG4_WR_ADDR_MASK1 = crate::Reg<sel_ag4_wr_addr_mask1::SEL_AG4_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_mask1::R), [`W`](sel_ag5_wr_addr_mask1::W)."]
pub type SEL_AG5_WR_ADDR_MASK1 = crate::Reg<sel_ag5_wr_addr_mask1::SEL_AG5_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_mask1::R), [`W`](sel_ag6_wr_addr_mask1::W)."]
pub type SEL_AG6_WR_ADDR_MASK1 = crate::Reg<sel_ag6_wr_addr_mask1::SEL_AG6_WR_ADDR_MASK1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_mask1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_mask2::R), [`W`](sel_ag0_wr_addr_mask2::W)."]
pub type SEL_AG0_WR_ADDR_MASK2 = crate::Reg<sel_ag0_wr_addr_mask2::SEL_AG0_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_mask2::R), [`W`](sel_ag1_wr_addr_mask2::W)."]
pub type SEL_AG1_WR_ADDR_MASK2 = crate::Reg<sel_ag1_wr_addr_mask2::SEL_AG1_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_mask2::R), [`W`](sel_ag2_wr_addr_mask2::W)."]
pub type SEL_AG2_WR_ADDR_MASK2 = crate::Reg<sel_ag2_wr_addr_mask2::SEL_AG2_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_mask2::R), [`W`](sel_ag3_wr_addr_mask2::W)."]
pub type SEL_AG3_WR_ADDR_MASK2 = crate::Reg<sel_ag3_wr_addr_mask2::SEL_AG3_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_mask2::R), [`W`](sel_ag4_wr_addr_mask2::W)."]
pub type SEL_AG4_WR_ADDR_MASK2 = crate::Reg<sel_ag4_wr_addr_mask2::SEL_AG4_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_mask2::R), [`W`](sel_ag5_wr_addr_mask2::W)."]
pub type SEL_AG5_WR_ADDR_MASK2 = crate::Reg<sel_ag5_wr_addr_mask2::SEL_AG5_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_mask2::R), [`W`](sel_ag6_wr_addr_mask2::W)."]
pub type SEL_AG6_WR_ADDR_MASK2 = crate::Reg<sel_ag6_wr_addr_mask2::SEL_AG6_WR_ADDR_MASK2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_mask2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_filter0::R), [`W`](sel_ag0_rd_addr_filter0::W)."]
pub type SEL_AG0_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag0_rd_addr_filter0::SEL_AG0_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_filter0::R), [`W`](sel_ag1_rd_addr_filter0::W)."]
pub type SEL_AG1_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag1_rd_addr_filter0::SEL_AG1_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_filter0::R), [`W`](sel_ag2_rd_addr_filter0::W)."]
pub type SEL_AG2_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag2_rd_addr_filter0::SEL_AG2_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_filter0::R), [`W`](sel_ag3_rd_addr_filter0::W)."]
pub type SEL_AG3_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag3_rd_addr_filter0::SEL_AG3_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_filter0::R), [`W`](sel_ag4_rd_addr_filter0::W)."]
pub type SEL_AG4_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag4_rd_addr_filter0::SEL_AG4_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_filter0::R), [`W`](sel_ag5_rd_addr_filter0::W)."]
pub type SEL_AG5_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag5_rd_addr_filter0::SEL_AG5_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_filter0::R), [`W`](sel_ag6_rd_addr_filter0::W)."]
pub type SEL_AG6_RD_ADDR_FILTER0 =
    crate::Reg<sel_ag6_rd_addr_filter0::SEL_AG6_RD_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_filter1::R), [`W`](sel_ag0_rd_addr_filter1::W)."]
pub type SEL_AG0_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag0_rd_addr_filter1::SEL_AG0_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_filter1::R), [`W`](sel_ag1_rd_addr_filter1::W)."]
pub type SEL_AG1_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag1_rd_addr_filter1::SEL_AG1_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_filter1::R), [`W`](sel_ag2_rd_addr_filter1::W)."]
pub type SEL_AG2_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag2_rd_addr_filter1::SEL_AG2_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_filter1::R), [`W`](sel_ag3_rd_addr_filter1::W)."]
pub type SEL_AG3_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag3_rd_addr_filter1::SEL_AG3_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_filter1::R), [`W`](sel_ag4_rd_addr_filter1::W)."]
pub type SEL_AG4_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag4_rd_addr_filter1::SEL_AG4_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_filter1::R), [`W`](sel_ag5_rd_addr_filter1::W)."]
pub type SEL_AG5_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag5_rd_addr_filter1::SEL_AG5_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_filter1::R), [`W`](sel_ag6_rd_addr_filter1::W)."]
pub type SEL_AG6_RD_ADDR_FILTER1 =
    crate::Reg<sel_ag6_rd_addr_filter1::SEL_AG6_RD_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_addr_filter2::R), [`W`](sel_ag0_rd_addr_filter2::W)."]
pub type SEL_AG0_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag0_rd_addr_filter2::SEL_AG0_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_addr_filter2::R), [`W`](sel_ag1_rd_addr_filter2::W)."]
pub type SEL_AG1_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag1_rd_addr_filter2::SEL_AG1_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_addr_filter2::R), [`W`](sel_ag2_rd_addr_filter2::W)."]
pub type SEL_AG2_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag2_rd_addr_filter2::SEL_AG2_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_addr_filter2::R), [`W`](sel_ag3_rd_addr_filter2::W)."]
pub type SEL_AG3_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag3_rd_addr_filter2::SEL_AG3_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_addr_filter2::R), [`W`](sel_ag4_rd_addr_filter2::W)."]
pub type SEL_AG4_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag4_rd_addr_filter2::SEL_AG4_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_addr_filter2::R), [`W`](sel_ag5_rd_addr_filter2::W)."]
pub type SEL_AG5_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag5_rd_addr_filter2::SEL_AG5_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_addr_filter2::R), [`W`](sel_ag6_rd_addr_filter2::W)."]
pub type SEL_AG6_RD_ADDR_FILTER2 =
    crate::Reg<sel_ag6_rd_addr_filter2::SEL_AG6_RD_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_filter0::R), [`W`](sel_ag0_wr_addr_filter0::W)."]
pub type SEL_AG0_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag0_wr_addr_filter0::SEL_AG0_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_filter0::R), [`W`](sel_ag1_wr_addr_filter0::W)."]
pub type SEL_AG1_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag1_wr_addr_filter0::SEL_AG1_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_filter0::R), [`W`](sel_ag2_wr_addr_filter0::W)."]
pub type SEL_AG2_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag2_wr_addr_filter0::SEL_AG2_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_filter0::R), [`W`](sel_ag3_wr_addr_filter0::W)."]
pub type SEL_AG3_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag3_wr_addr_filter0::SEL_AG3_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_filter0::R), [`W`](sel_ag4_wr_addr_filter0::W)."]
pub type SEL_AG4_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag4_wr_addr_filter0::SEL_AG4_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_filter0::R), [`W`](sel_ag5_wr_addr_filter0::W)."]
pub type SEL_AG5_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag5_wr_addr_filter0::SEL_AG5_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_filter0::R), [`W`](sel_ag6_wr_addr_filter0::W)."]
pub type SEL_AG6_WR_ADDR_FILTER0 =
    crate::Reg<sel_ag6_wr_addr_filter0::SEL_AG6_WR_ADDR_FILTER0_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_filter0;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_filter1::R), [`W`](sel_ag0_wr_addr_filter1::W)."]
pub type SEL_AG0_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag0_wr_addr_filter1::SEL_AG0_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_filter1::R), [`W`](sel_ag1_wr_addr_filter1::W)."]
pub type SEL_AG1_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag1_wr_addr_filter1::SEL_AG1_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_filter1::R), [`W`](sel_ag2_wr_addr_filter1::W)."]
pub type SEL_AG2_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag2_wr_addr_filter1::SEL_AG2_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_filter1::R), [`W`](sel_ag3_wr_addr_filter1::W)."]
pub type SEL_AG3_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag3_wr_addr_filter1::SEL_AG3_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_filter1::R), [`W`](sel_ag4_wr_addr_filter1::W)."]
pub type SEL_AG4_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag4_wr_addr_filter1::SEL_AG4_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_filter1::R), [`W`](sel_ag5_wr_addr_filter1::W)."]
pub type SEL_AG5_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag5_wr_addr_filter1::SEL_AG5_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_filter1::R), [`W`](sel_ag6_wr_addr_filter1::W)."]
pub type SEL_AG6_WR_ADDR_FILTER1 =
    crate::Reg<sel_ag6_wr_addr_filter1::SEL_AG6_WR_ADDR_FILTER1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_filter1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_addr_filter2::R), [`W`](sel_ag0_wr_addr_filter2::W)."]
pub type SEL_AG0_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag0_wr_addr_filter2::SEL_AG0_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_addr_filter2::R), [`W`](sel_ag1_wr_addr_filter2::W)."]
pub type SEL_AG1_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag1_wr_addr_filter2::SEL_AG1_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_addr_filter2::R), [`W`](sel_ag2_wr_addr_filter2::W)."]
pub type SEL_AG2_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag2_wr_addr_filter2::SEL_AG2_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_addr_filter2::R), [`W`](sel_ag3_wr_addr_filter2::W)."]
pub type SEL_AG3_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag3_wr_addr_filter2::SEL_AG3_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_addr_filter2::R), [`W`](sel_ag4_wr_addr_filter2::W)."]
pub type SEL_AG4_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag4_wr_addr_filter2::SEL_AG4_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_addr_filter2::R), [`W`](sel_ag5_wr_addr_filter2::W)."]
pub type SEL_AG5_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag5_wr_addr_filter2::SEL_AG5_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_addr_filter2::R), [`W`](sel_ag6_wr_addr_filter2::W)."]
pub type SEL_AG6_WR_ADDR_FILTER2 =
    crate::Reg<sel_ag6_wr_addr_filter2::SEL_AG6_WR_ADDR_FILTER2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_addr_filter2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_select1::R), [`W`](sel_ag0_metric_select1::W)."]
pub type SEL_AG0_METRIC_SELECT1 = crate::Reg<sel_ag0_metric_select1::SEL_AG0_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_select1::R), [`W`](sel_ag1_metric_select1::W)."]
pub type SEL_AG1_METRIC_SELECT1 = crate::Reg<sel_ag1_metric_select1::SEL_AG1_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_select1::R), [`W`](sel_ag2_metric_select1::W)."]
pub type SEL_AG2_METRIC_SELECT1 = crate::Reg<sel_ag2_metric_select1::SEL_AG2_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_select1::R), [`W`](sel_ag3_metric_select1::W)."]
pub type SEL_AG3_METRIC_SELECT1 = crate::Reg<sel_ag3_metric_select1::SEL_AG3_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_select1::R), [`W`](sel_ag4_metric_select1::W)."]
pub type SEL_AG4_METRIC_SELECT1 = crate::Reg<sel_ag4_metric_select1::SEL_AG4_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_select1::R), [`W`](sel_ag5_metric_select1::W)."]
pub type SEL_AG5_METRIC_SELECT1 = crate::Reg<sel_ag5_metric_select1::SEL_AG5_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_select1::R), [`W`](sel_ag6_metric_select1::W)."]
pub type SEL_AG6_METRIC_SELECT1 = crate::Reg<sel_ag6_metric_select1::SEL_AG6_METRIC_SELECT1_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_select1;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_metric_select2::R), [`W`](sel_ag0_metric_select2::W)."]
pub type SEL_AG0_METRIC_SELECT2 = crate::Reg<sel_ag0_metric_select2::SEL_AG0_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_metric_select2::R), [`W`](sel_ag1_metric_select2::W)."]
pub type SEL_AG1_METRIC_SELECT2 = crate::Reg<sel_ag1_metric_select2::SEL_AG1_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_metric_select2::R), [`W`](sel_ag2_metric_select2::W)."]
pub type SEL_AG2_METRIC_SELECT2 = crate::Reg<sel_ag2_metric_select2::SEL_AG2_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_metric_select2::R), [`W`](sel_ag3_metric_select2::W)."]
pub type SEL_AG3_METRIC_SELECT2 = crate::Reg<sel_ag3_metric_select2::SEL_AG3_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_metric_select2::R), [`W`](sel_ag4_metric_select2::W)."]
pub type SEL_AG4_METRIC_SELECT2 = crate::Reg<sel_ag4_metric_select2::SEL_AG4_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_metric_select2::R), [`W`](sel_ag5_metric_select2::W)."]
pub type SEL_AG5_METRIC_SELECT2 = crate::Reg<sel_ag5_metric_select2::SEL_AG5_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_metric_select2::R), [`W`](sel_ag6_metric_select2::W)."]
pub type SEL_AG6_METRIC_SELECT2 = crate::Reg<sel_ag6_metric_select2::SEL_AG6_METRIC_SELECT2_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_metric_select2;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_rd_addr_region_sel::R), [`W`](sel_ag_rd_addr_region_sel::W)."]
pub type SEL_AG_RD_ADDR_REGION_SEL =
    crate::Reg<sel_ag_rd_addr_region_sel::SEL_AG_RD_ADDR_REGION_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_rd_addr_region_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_wr_addr_region_sel::R), [`W`](sel_ag_wr_addr_region_sel::W)."]
pub type SEL_AG_WR_ADDR_REGION_SEL =
    crate::Reg<sel_ag_wr_addr_region_sel::SEL_AG_WR_ADDR_REGION_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_wr_addr_region_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_addr_filter_en::R), [`W`](sel_ag_addr_filter_en::W)."]
pub type SEL_AG_ADDR_FILTER_EN = crate::Reg<sel_ag_addr_filter_en::SEL_AG_ADDR_FILTER_EN_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_addr_filter_en;
#[doc = "reserved\n\nWrite-only, reset value `0`. Fields: [`W`](sel_ag_sw_record_stop_en::W)."]
pub type SEL_AG_SW_RECORD_STOP_EN =
    crate::Reg<sel_ag_sw_record_stop_en::SEL_AG_SW_RECORD_STOP_EN_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_sw_record_stop_en;
#[doc = "reserved\n\nWrite-only, reset value `0`. Fields: [`W`](sel_ag_sw_record_stop_clr::W)."]
pub type SEL_AG_SW_RECORD_STOP_CLR =
    crate::Reg<sel_ag_sw_record_stop_clr::SEL_AG_SW_RECORD_STOP_CLR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_sw_record_stop_clr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_ins_bandw_test_en::R), [`W`](sel_ag_ins_bandw_test_en::W)."]
pub type SEL_AG_INS_BANDW_TEST_EN =
    crate::Reg<sel_ag_ins_bandw_test_en::SEL_AG_INS_BANDW_TEST_EN_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_ins_bandw_test_en;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_sw_record_stop_data_limit::R), [`W`](sel_ag0_sw_record_stop_data_limit::W)."]
pub type SEL_AG0_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag0_sw_record_stop_data_limit::SEL_AG0_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_sw_record_stop_data_limit::R), [`W`](sel_ag1_sw_record_stop_data_limit::W)."]
pub type SEL_AG1_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag1_sw_record_stop_data_limit::SEL_AG1_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_sw_record_stop_data_limit::R), [`W`](sel_ag2_sw_record_stop_data_limit::W)."]
pub type SEL_AG2_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag2_sw_record_stop_data_limit::SEL_AG2_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_sw_record_stop_data_limit::R), [`W`](sel_ag3_sw_record_stop_data_limit::W)."]
pub type SEL_AG3_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag3_sw_record_stop_data_limit::SEL_AG3_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_sw_record_stop_data_limit::R), [`W`](sel_ag4_sw_record_stop_data_limit::W)."]
pub type SEL_AG4_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag4_sw_record_stop_data_limit::SEL_AG4_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_sw_record_stop_data_limit::R), [`W`](sel_ag5_sw_record_stop_data_limit::W)."]
pub type SEL_AG5_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag5_sw_record_stop_data_limit::SEL_AG5_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_sw_record_stop_data_limit::R), [`W`](sel_ag6_sw_record_stop_data_limit::W)."]
pub type SEL_AG6_SW_RECORD_STOP_DATA_LIMIT =
    crate::Reg<sel_ag6_sw_record_stop_data_limit::SEL_AG6_SW_RECORD_STOP_DATA_LIMIT_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_sw_record_stop_data_limit;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_id_mask::R), [`W`](sel_ag0_id_mask::W)."]
pub type SEL_AG0_ID_MASK = crate::Reg<sel_ag0_id_mask::SEL_AG0_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_id_mask::R), [`W`](sel_ag1_id_mask::W)."]
pub type SEL_AG1_ID_MASK = crate::Reg<sel_ag1_id_mask::SEL_AG1_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_id_mask::R), [`W`](sel_ag2_id_mask::W)."]
pub type SEL_AG2_ID_MASK = crate::Reg<sel_ag2_id_mask::SEL_AG2_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_id_mask::R), [`W`](sel_ag3_id_mask::W)."]
pub type SEL_AG3_ID_MASK = crate::Reg<sel_ag3_id_mask::SEL_AG3_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_id_mask::R), [`W`](sel_ag4_id_mask::W)."]
pub type SEL_AG4_ID_MASK = crate::Reg<sel_ag4_id_mask::SEL_AG4_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_id_mask::R), [`W`](sel_ag5_id_mask::W)."]
pub type SEL_AG5_ID_MASK = crate::Reg<sel_ag5_id_mask::SEL_AG5_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_id_mask::R), [`W`](sel_ag6_id_mask::W)."]
pub type SEL_AG6_ID_MASK = crate::Reg<sel_ag6_id_mask::SEL_AG6_ID_MASK_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_id_mask;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_id_filter::R), [`W`](sel_ag0_id_filter::W)."]
pub type SEL_AG0_ID_FILTER = crate::Reg<sel_ag0_id_filter::SEL_AG0_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_id_filter::R), [`W`](sel_ag1_id_filter::W)."]
pub type SEL_AG1_ID_FILTER = crate::Reg<sel_ag1_id_filter::SEL_AG1_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_id_filter::R), [`W`](sel_ag2_id_filter::W)."]
pub type SEL_AG2_ID_FILTER = crate::Reg<sel_ag2_id_filter::SEL_AG2_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_id_filter::R), [`W`](sel_ag3_id_filter::W)."]
pub type SEL_AG3_ID_FILTER = crate::Reg<sel_ag3_id_filter::SEL_AG3_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_id_filter::R), [`W`](sel_ag4_id_filter::W)."]
pub type SEL_AG4_ID_FILTER = crate::Reg<sel_ag4_id_filter::SEL_AG4_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_id_filter::R), [`W`](sel_ag5_id_filter::W)."]
pub type SEL_AG5_ID_FILTER = crate::Reg<sel_ag5_id_filter::SEL_AG5_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_id_filter::R), [`W`](sel_ag6_id_filter::W)."]
pub type SEL_AG6_ID_FILTER = crate::Reg<sel_ag6_id_filter::SEL_AG6_ID_FILTER_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_id_filter;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_bandw_test_en::R), [`W`](sel_ag_bandw_test_en::W)."]
pub type SEL_AG_BANDW_TEST_EN = crate::Reg<sel_ag_bandw_test_en::SEL_AG_BANDW_TEST_EN_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_bandw_test_en;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_bandw_test_stop::R), [`W`](sel_ag_bandw_test_stop::W)."]
pub type SEL_AG_BANDW_TEST_STOP = crate::Reg<sel_ag_bandw_test_stop::SEL_AG_BANDW_TEST_STOP_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_bandw_test_stop;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_bandw_trigger_in_sel::R), [`W`](sel_ag0_bandw_trigger_in_sel::W)."]
pub type SEL_AG0_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag0_bandw_trigger_in_sel::SEL_AG0_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_bandw_trigger_in_sel::R), [`W`](sel_ag1_bandw_trigger_in_sel::W)."]
pub type SEL_AG1_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag1_bandw_trigger_in_sel::SEL_AG1_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_bandw_trigger_in_sel::R), [`W`](sel_ag2_bandw_trigger_in_sel::W)."]
pub type SEL_AG2_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag2_bandw_trigger_in_sel::SEL_AG2_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_bandw_trigger_in_sel::R), [`W`](sel_ag3_bandw_trigger_in_sel::W)."]
pub type SEL_AG3_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag3_bandw_trigger_in_sel::SEL_AG3_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_bandw_trigger_in_sel::R), [`W`](sel_ag4_bandw_trigger_in_sel::W)."]
pub type SEL_AG4_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag4_bandw_trigger_in_sel::SEL_AG4_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_bandw_trigger_in_sel::R), [`W`](sel_ag5_bandw_trigger_in_sel::W)."]
pub type SEL_AG5_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag5_bandw_trigger_in_sel::SEL_AG5_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_bandw_trigger_in_sel::R), [`W`](sel_ag6_bandw_trigger_in_sel::W)."]
pub type SEL_AG6_BANDW_TRIGGER_IN_SEL =
    crate::Reg<sel_ag6_bandw_trigger_in_sel::SEL_AG6_BANDW_TRIGGER_IN_SEL_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_bandw_trigger_in_sel;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag0_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG0_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag0_wr_bandw_cnt_valid_strobe_num::SEL_AG0_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag1_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG1_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag1_wr_bandw_cnt_valid_strobe_num::SEL_AG1_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag2_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag2_wr_bandw_cnt_valid_strobe_num::SEL_AG2_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag3_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG3_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag3_wr_bandw_cnt_valid_strobe_num::SEL_AG3_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag4_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG4_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag4_wr_bandw_cnt_valid_strobe_num::SEL_AG4_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag5_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG5_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag5_wr_bandw_cnt_valid_strobe_num::SEL_AG5_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_wr_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag6_wr_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG6_WR_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag6_wr_bandw_cnt_valid_strobe_num::SEL_AG6_WR_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_wr_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag0_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG0_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag0_rd_bandw_cnt_valid_strobe_num::SEL_AG0_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag1_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG1_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag1_rd_bandw_cnt_valid_strobe_num::SEL_AG1_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag2_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG2_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag2_rd_bandw_cnt_valid_strobe_num::SEL_AG2_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag3_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG3_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag3_rd_bandw_cnt_valid_strobe_num::SEL_AG3_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag4_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG4_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag4_rd_bandw_cnt_valid_strobe_num::SEL_AG4_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag5_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG5_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag5_rd_bandw_cnt_valid_strobe_num::SEL_AG5_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_rd_bandw_cnt_valid_strobe_num::R), [`W`](sel_ag6_rd_bandw_cnt_valid_strobe_num::W)."]
pub type SEL_AG6_RD_BANDW_CNT_VALID_STROBE_NUM =
    crate::Reg<sel_ag6_rd_bandw_cnt_valid_strobe_num::SEL_AG6_RD_BANDW_CNT_VALID_STROBE_NUM_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_rd_bandw_cnt_valid_strobe_num;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag0_ins_bandw_time_thr::R), [`W`](sel_ag0_ins_bandw_time_thr::W)."]
pub type SEL_AG0_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag0_ins_bandw_time_thr::SEL_AG0_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag0_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag1_ins_bandw_time_thr::R), [`W`](sel_ag1_ins_bandw_time_thr::W)."]
pub type SEL_AG1_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag1_ins_bandw_time_thr::SEL_AG1_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag1_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag2_ins_bandw_time_thr::R), [`W`](sel_ag2_ins_bandw_time_thr::W)."]
pub type SEL_AG2_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag2_ins_bandw_time_thr::SEL_AG2_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag2_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag3_ins_bandw_time_thr::R), [`W`](sel_ag3_ins_bandw_time_thr::W)."]
pub type SEL_AG3_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag3_ins_bandw_time_thr::SEL_AG3_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag3_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag4_ins_bandw_time_thr::R), [`W`](sel_ag4_ins_bandw_time_thr::W)."]
pub type SEL_AG4_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag4_ins_bandw_time_thr::SEL_AG4_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag4_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag5_ins_bandw_time_thr::R), [`W`](sel_ag5_ins_bandw_time_thr::W)."]
pub type SEL_AG5_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag5_ins_bandw_time_thr::SEL_AG5_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag5_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag6_ins_bandw_time_thr::R), [`W`](sel_ag6_ins_bandw_time_thr::W)."]
pub type SEL_AG6_INS_BANDW_TIME_THR =
    crate::Reg<sel_ag6_ins_bandw_time_thr::SEL_AG6_INS_BANDW_TIME_THR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag6_ins_bandw_time_thr;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_int_raw::R), [`W`](sel_ag_int_raw::W)."]
pub type SEL_AG_INT_RAW = crate::Reg<sel_ag_int_raw::SEL_AG_INT_RAW_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_int_raw;
#[doc = "reserved\n\nRead-only, reset value `0`. Fields: [`R`](sel_ag_int_st::R)."]
pub type SEL_AG_INT_ST = crate::Reg<sel_ag_int_st::SEL_AG_INT_ST_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_int_st;
#[doc = "reserved\n\nRead-write, reset value `0`. Fields: [`R`](sel_ag_int_ena::R), [`W`](sel_ag_int_ena::W)."]
pub type SEL_AG_INT_ENA = crate::Reg<sel_ag_int_ena::SEL_AG_INT_ENA_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_int_ena;
#[doc = "reserved\n\nWrite-only, reset value `0`. Fields: [`W`](sel_ag_int_clr::W)."]
pub type SEL_AG_INT_CLR = crate::Reg<sel_ag_int_clr::SEL_AG_INT_CLR_SPEC>;
#[doc = "reserved"]
pub mod sel_ag_int_clr;
#[doc = "reserved\n\nRead-write, reset value `0x0026_3d2e`. Fields: [`R`](date::R), [`W`](date::W)."]
pub type DATE = crate::Reg<date::DATE_SPEC>;
#[doc = "reserved"]
pub mod date;
