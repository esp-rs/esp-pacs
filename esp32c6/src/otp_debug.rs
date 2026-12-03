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
    #[doc = "0x00 - Otp debuger block0 data register1."]
    #[inline(always)]
    pub const fn wr_dis(self) -> WR_DIS {
        unsafe { <WR_DIS>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - Otp debuger block0 data register2."]
    #[inline(always)]
    pub const fn blk0_backup1_w1(self) -> BLK0_BACKUP1_W1 {
        unsafe { <BLK0_BACKUP1_W1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Otp debuger block0 data register3."]
    #[inline(always)]
    pub const fn blk0_backup1_w2(self) -> BLK0_BACKUP1_W2 {
        unsafe { <BLK0_BACKUP1_W2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - Otp debuger block0 data register4."]
    #[inline(always)]
    pub const fn blk0_backup1_w3(self) -> BLK0_BACKUP1_W3 {
        unsafe { <BLK0_BACKUP1_W3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - Otp debuger block0 data register5."]
    #[inline(always)]
    pub const fn blk0_backup1_w4(self) -> BLK0_BACKUP1_W4 {
        unsafe { <BLK0_BACKUP1_W4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - Otp debuger block0 data register6."]
    #[inline(always)]
    pub const fn blk0_backup1_w5(self) -> BLK0_BACKUP1_W5 {
        unsafe { <BLK0_BACKUP1_W5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - Otp debuger block0 data register7."]
    #[inline(always)]
    pub const fn blk0_backup2_w1(self) -> BLK0_BACKUP2_W1 {
        unsafe { <BLK0_BACKUP2_W1>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Otp debuger block0 data register8."]
    #[inline(always)]
    pub const fn blk0_backup2_w2(self) -> BLK0_BACKUP2_W2 {
        unsafe { <BLK0_BACKUP2_W2>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - Otp debuger block0 data register9."]
    #[inline(always)]
    pub const fn blk0_backup2_w3(self) -> BLK0_BACKUP2_W3 {
        unsafe { <BLK0_BACKUP2_W3>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - Otp debuger block0 data register10."]
    #[inline(always)]
    pub const fn blk0_backup2_w4(self) -> BLK0_BACKUP2_W4 {
        unsafe { <BLK0_BACKUP2_W4>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Otp debuger block0 data register11."]
    #[inline(always)]
    pub const fn blk0_backup2_w5(self) -> BLK0_BACKUP2_W5 {
        unsafe { <BLK0_BACKUP2_W5>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - Otp debuger block0 data register12."]
    #[inline(always)]
    pub const fn blk0_backup3_w1(self) -> BLK0_BACKUP3_W1 {
        unsafe { <BLK0_BACKUP3_W1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - Otp debuger block0 data register13."]
    #[inline(always)]
    pub const fn blk0_backup3_w2(self) -> BLK0_BACKUP3_W2 {
        unsafe { <BLK0_BACKUP3_W2>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - Otp debuger block0 data register14."]
    #[inline(always)]
    pub const fn blk0_backup3_w3(self) -> BLK0_BACKUP3_W3 {
        unsafe { <BLK0_BACKUP3_W3>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - Otp debuger block0 data register15."]
    #[inline(always)]
    pub const fn blk0_backup3_w4(self) -> BLK0_BACKUP3_W4 {
        unsafe { <BLK0_BACKUP3_W4>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - Otp debuger block0 data register16."]
    #[inline(always)]
    pub const fn blk0_backup3_w5(self) -> BLK0_BACKUP3_W5 {
        unsafe { <BLK0_BACKUP3_W5>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - Otp debuger block0 data register17."]
    #[inline(always)]
    pub const fn blk0_backup4_w1(self) -> BLK0_BACKUP4_W1 {
        unsafe { <BLK0_BACKUP4_W1>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - Otp debuger block0 data register18."]
    #[inline(always)]
    pub const fn blk0_backup4_w2(self) -> BLK0_BACKUP4_W2 {
        unsafe { <BLK0_BACKUP4_W2>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Otp debuger block0 data register19."]
    #[inline(always)]
    pub const fn blk0_backup4_w3(self) -> BLK0_BACKUP4_W3 {
        unsafe { <BLK0_BACKUP4_W3>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - Otp debuger block0 data register20."]
    #[inline(always)]
    pub const fn blk0_backup4_w4(self) -> BLK0_BACKUP4_W4 {
        unsafe { <BLK0_BACKUP4_W4>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - Otp debuger block0 data register21."]
    #[inline(always)]
    pub const fn blk0_backup4_w5(self) -> BLK0_BACKUP4_W5 {
        unsafe { <BLK0_BACKUP4_W5>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - Otp debuger block1 data register1."]
    #[inline(always)]
    pub const fn blk1_w1(self) -> BLK1_W1 {
        unsafe { <BLK1_W1>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - Otp debuger block1 data register2."]
    #[inline(always)]
    pub const fn blk1_w2(self) -> BLK1_W2 {
        unsafe { <BLK1_W2>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - Otp debuger block1 data register3."]
    #[inline(always)]
    pub const fn blk1_w3(self) -> BLK1_W3 {
        unsafe { <BLK1_W3>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - Otp debuger block1 data register4."]
    #[inline(always)]
    pub const fn blk1_w4(self) -> BLK1_W4 {
        unsafe { <BLK1_W4>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - Otp debuger block1 data register5."]
    #[inline(always)]
    pub const fn blk1_w5(self) -> BLK1_W5 {
        unsafe { <BLK1_W5>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - Otp debuger block1 data register6."]
    #[inline(always)]
    pub const fn blk1_w6(self) -> BLK1_W6 {
        unsafe { <BLK1_W6>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - Otp debuger block1 data register7."]
    #[inline(always)]
    pub const fn blk1_w7(self) -> BLK1_W7 {
        unsafe { <BLK1_W7>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - Otp debuger block1 data register8."]
    #[inline(always)]
    pub const fn blk1_w8(self) -> BLK1_W8 {
        unsafe { <BLK1_W8>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - Otp debuger block1 data register9."]
    #[inline(always)]
    pub const fn blk1_w9(self) -> BLK1_W9 {
        unsafe { <BLK1_W9>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - Otp debuger block2 data register1."]
    #[inline(always)]
    pub const fn blk2_w1(self) -> BLK2_W1 {
        unsafe { <BLK2_W1>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - Otp debuger block2 data register2."]
    #[inline(always)]
    pub const fn blk2_w2(self) -> BLK2_W2 {
        unsafe { <BLK2_W2>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - Otp debuger block2 data register3."]
    #[inline(always)]
    pub const fn blk2_w3(self) -> BLK2_W3 {
        unsafe { <BLK2_W3>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - Otp debuger block2 data register4."]
    #[inline(always)]
    pub const fn blk2_w4(self) -> BLK2_W4 {
        unsafe { <BLK2_W4>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - Otp debuger block2 data register5."]
    #[inline(always)]
    pub const fn blk2_w5(self) -> BLK2_W5 {
        unsafe { <BLK2_W5>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - Otp debuger block2 data register6."]
    #[inline(always)]
    pub const fn blk2_w6(self) -> BLK2_W6 {
        unsafe { <BLK2_W6>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - Otp debuger block2 data register7."]
    #[inline(always)]
    pub const fn blk2_w7(self) -> BLK2_W7 {
        unsafe { <BLK2_W7>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - Otp debuger block2 data register8."]
    #[inline(always)]
    pub const fn blk2_w8(self) -> BLK2_W8 {
        unsafe { <BLK2_W8>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - Otp debuger block2 data register9."]
    #[inline(always)]
    pub const fn blk2_w9(self) -> BLK2_W9 {
        unsafe { <BLK2_W9>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - Otp debuger block2 data register10."]
    #[inline(always)]
    pub const fn blk2_w10(self) -> BLK2_W10 {
        unsafe { <BLK2_W10>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - Otp debuger block2 data register11."]
    #[inline(always)]
    pub const fn blk2_w11(self) -> BLK2_W11 {
        unsafe { <BLK2_W11>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - Otp debuger block3 data register1."]
    #[inline(always)]
    pub const fn blk3_w1(self) -> BLK3_W1 {
        unsafe { <BLK3_W1>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - Otp debuger block3 data register2."]
    #[inline(always)]
    pub const fn blk3_w2(self) -> BLK3_W2 {
        unsafe { <BLK3_W2>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - Otp debuger block3 data register3."]
    #[inline(always)]
    pub const fn blk3_w3(self) -> BLK3_W3 {
        unsafe { <BLK3_W3>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - Otp debuger block3 data register4."]
    #[inline(always)]
    pub const fn blk3_w4(self) -> BLK3_W4 {
        unsafe { <BLK3_W4>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - Otp debuger block3 data register5."]
    #[inline(always)]
    pub const fn blk3_w5(self) -> BLK3_W5 {
        unsafe { <BLK3_W5>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - Otp debuger block3 data register6."]
    #[inline(always)]
    pub const fn blk3_w6(self) -> BLK3_W6 {
        unsafe { <BLK3_W6>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - Otp debuger block3 data register7."]
    #[inline(always)]
    pub const fn blk3_w7(self) -> BLK3_W7 {
        unsafe { <BLK3_W7>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - Otp debuger block3 data register8."]
    #[inline(always)]
    pub const fn blk3_w8(self) -> BLK3_W8 {
        unsafe { <BLK3_W8>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - Otp debuger block3 data register9."]
    #[inline(always)]
    pub const fn blk3_w9(self) -> BLK3_W9 {
        unsafe { <BLK3_W9>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - Otp debuger block3 data register10."]
    #[inline(always)]
    pub const fn blk3_w10(self) -> BLK3_W10 {
        unsafe { <BLK3_W10>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - Otp debuger block3 data register11."]
    #[inline(always)]
    pub const fn blk3_w11(self) -> BLK3_W11 {
        unsafe { <BLK3_W11>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - Otp debuger block4 data register1."]
    #[inline(always)]
    pub const fn blk4_w1(self) -> BLK4_W1 {
        unsafe { <BLK4_W1>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - Otp debuger block4 data register2."]
    #[inline(always)]
    pub const fn blk4_w2(self) -> BLK4_W2 {
        unsafe { <BLK4_W2>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - Otp debuger block4 data register3."]
    #[inline(always)]
    pub const fn blk4_w3(self) -> BLK4_W3 {
        unsafe { <BLK4_W3>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - Otp debuger block4 data register4."]
    #[inline(always)]
    pub const fn blk4_w4(self) -> BLK4_W4 {
        unsafe { <BLK4_W4>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - Otp debuger block4 data register5."]
    #[inline(always)]
    pub const fn blk4_w5(self) -> BLK4_W5 {
        unsafe { <BLK4_W5>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - Otp debuger block4 data register6."]
    #[inline(always)]
    pub const fn blk4_w6(self) -> BLK4_W6 {
        unsafe { <BLK4_W6>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - Otp debuger block4 data register7."]
    #[inline(always)]
    pub const fn blk4_w7(self) -> BLK4_W7 {
        unsafe { <BLK4_W7>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - Otp debuger block4 data register8."]
    #[inline(always)]
    pub const fn blk4_w8(self) -> BLK4_W8 {
        unsafe { <BLK4_W8>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - Otp debuger block4 data register9."]
    #[inline(always)]
    pub const fn blk4_w9(self) -> BLK4_W9 {
        unsafe { <BLK4_W9>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - Otp debuger block4 data registe10."]
    #[inline(always)]
    pub const fn blk4_w10(self) -> BLK4_W10 {
        unsafe { <BLK4_W10>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - Otp debuger block4 data register11."]
    #[inline(always)]
    pub const fn blk4_w11(self) -> BLK4_W11 {
        unsafe { <BLK4_W11>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - Otp debuger block5 data register1."]
    #[inline(always)]
    pub const fn blk5_w1(self) -> BLK5_W1 {
        unsafe { <BLK5_W1>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - Otp debuger block5 data register2."]
    #[inline(always)]
    pub const fn blk5_w2(self) -> BLK5_W2 {
        unsafe { <BLK5_W2>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - Otp debuger block5 data register3."]
    #[inline(always)]
    pub const fn blk5_w3(self) -> BLK5_W3 {
        unsafe { <BLK5_W3>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - Otp debuger block5 data register4."]
    #[inline(always)]
    pub const fn blk5_w4(self) -> BLK5_W4 {
        unsafe { <BLK5_W4>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - Otp debuger block5 data register5."]
    #[inline(always)]
    pub const fn blk5_w5(self) -> BLK5_W5 {
        unsafe { <BLK5_W5>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - Otp debuger block5 data register6."]
    #[inline(always)]
    pub const fn blk5_w6(self) -> BLK5_W6 {
        unsafe { <BLK5_W6>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - Otp debuger block5 data register7."]
    #[inline(always)]
    pub const fn blk5_w7(self) -> BLK5_W7 {
        unsafe { <BLK5_W7>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - Otp debuger block5 data register8."]
    #[inline(always)]
    pub const fn blk5_w8(self) -> BLK5_W8 {
        unsafe { <BLK5_W8>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - Otp debuger block5 data register9."]
    #[inline(always)]
    pub const fn blk5_w9(self) -> BLK5_W9 {
        unsafe { <BLK5_W9>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x120 - Otp debuger block5 data register10."]
    #[inline(always)]
    pub const fn blk5_w10(self) -> BLK5_W10 {
        unsafe { <BLK5_W10>::from_ptr(self.ptr.wrapping_add(288).cast()) }
    }
    #[doc = "0x124 - Otp debuger block5 data register11."]
    #[inline(always)]
    pub const fn blk5_w11(self) -> BLK5_W11 {
        unsafe { <BLK5_W11>::from_ptr(self.ptr.wrapping_add(292).cast()) }
    }
    #[doc = "0x128 - Otp debuger block6 data register1."]
    #[inline(always)]
    pub const fn blk6_w1(self) -> BLK6_W1 {
        unsafe { <BLK6_W1>::from_ptr(self.ptr.wrapping_add(296).cast()) }
    }
    #[doc = "0x12c - Otp debuger block6 data register2."]
    #[inline(always)]
    pub const fn blk6_w2(self) -> BLK6_W2 {
        unsafe { <BLK6_W2>::from_ptr(self.ptr.wrapping_add(300).cast()) }
    }
    #[doc = "0x130 - Otp debuger block6 data register3."]
    #[inline(always)]
    pub const fn blk6_w3(self) -> BLK6_W3 {
        unsafe { <BLK6_W3>::from_ptr(self.ptr.wrapping_add(304).cast()) }
    }
    #[doc = "0x134 - Otp debuger block6 data register4."]
    #[inline(always)]
    pub const fn blk6_w4(self) -> BLK6_W4 {
        unsafe { <BLK6_W4>::from_ptr(self.ptr.wrapping_add(308).cast()) }
    }
    #[doc = "0x138 - Otp debuger block6 data register5."]
    #[inline(always)]
    pub const fn blk6_w5(self) -> BLK6_W5 {
        unsafe { <BLK6_W5>::from_ptr(self.ptr.wrapping_add(312).cast()) }
    }
    #[doc = "0x13c - Otp debuger block6 data register6."]
    #[inline(always)]
    pub const fn blk6_w6(self) -> BLK6_W6 {
        unsafe { <BLK6_W6>::from_ptr(self.ptr.wrapping_add(316).cast()) }
    }
    #[doc = "0x140 - Otp debuger block6 data register7."]
    #[inline(always)]
    pub const fn blk6_w7(self) -> BLK6_W7 {
        unsafe { <BLK6_W7>::from_ptr(self.ptr.wrapping_add(320).cast()) }
    }
    #[doc = "0x144 - Otp debuger block6 data register8."]
    #[inline(always)]
    pub const fn blk6_w8(self) -> BLK6_W8 {
        unsafe { <BLK6_W8>::from_ptr(self.ptr.wrapping_add(324).cast()) }
    }
    #[doc = "0x148 - Otp debuger block6 data register9."]
    #[inline(always)]
    pub const fn blk6_w9(self) -> BLK6_W9 {
        unsafe { <BLK6_W9>::from_ptr(self.ptr.wrapping_add(328).cast()) }
    }
    #[doc = "0x14c - Otp debuger block6 data register10."]
    #[inline(always)]
    pub const fn blk6_w10(self) -> BLK6_W10 {
        unsafe { <BLK6_W10>::from_ptr(self.ptr.wrapping_add(332).cast()) }
    }
    #[doc = "0x150 - Otp debuger block6 data register11."]
    #[inline(always)]
    pub const fn blk6_w11(self) -> BLK6_W11 {
        unsafe { <BLK6_W11>::from_ptr(self.ptr.wrapping_add(336).cast()) }
    }
    #[doc = "0x154 - Otp debuger block7 data register1."]
    #[inline(always)]
    pub const fn blk7_w1(self) -> BLK7_W1 {
        unsafe { <BLK7_W1>::from_ptr(self.ptr.wrapping_add(340).cast()) }
    }
    #[doc = "0x158 - Otp debuger block7 data register2."]
    #[inline(always)]
    pub const fn blk7_w2(self) -> BLK7_W2 {
        unsafe { <BLK7_W2>::from_ptr(self.ptr.wrapping_add(344).cast()) }
    }
    #[doc = "0x15c - Otp debuger block7 data register3."]
    #[inline(always)]
    pub const fn blk7_w3(self) -> BLK7_W3 {
        unsafe { <BLK7_W3>::from_ptr(self.ptr.wrapping_add(348).cast()) }
    }
    #[doc = "0x160 - Otp debuger block7 data register4."]
    #[inline(always)]
    pub const fn blk7_w4(self) -> BLK7_W4 {
        unsafe { <BLK7_W4>::from_ptr(self.ptr.wrapping_add(352).cast()) }
    }
    #[doc = "0x164 - Otp debuger block7 data register5."]
    #[inline(always)]
    pub const fn blk7_w5(self) -> BLK7_W5 {
        unsafe { <BLK7_W5>::from_ptr(self.ptr.wrapping_add(356).cast()) }
    }
    #[doc = "0x168 - Otp debuger block7 data register6."]
    #[inline(always)]
    pub const fn blk7_w6(self) -> BLK7_W6 {
        unsafe { <BLK7_W6>::from_ptr(self.ptr.wrapping_add(360).cast()) }
    }
    #[doc = "0x16c - Otp debuger block7 data register7."]
    #[inline(always)]
    pub const fn blk7_w7(self) -> BLK7_W7 {
        unsafe { <BLK7_W7>::from_ptr(self.ptr.wrapping_add(364).cast()) }
    }
    #[doc = "0x170 - Otp debuger block7 data register8."]
    #[inline(always)]
    pub const fn blk7_w8(self) -> BLK7_W8 {
        unsafe { <BLK7_W8>::from_ptr(self.ptr.wrapping_add(368).cast()) }
    }
    #[doc = "0x174 - Otp debuger block7 data register9."]
    #[inline(always)]
    pub const fn blk7_w9(self) -> BLK7_W9 {
        unsafe { <BLK7_W9>::from_ptr(self.ptr.wrapping_add(372).cast()) }
    }
    #[doc = "0x178 - Otp debuger block7 data register10."]
    #[inline(always)]
    pub const fn blk7_w10(self) -> BLK7_W10 {
        unsafe { <BLK7_W10>::from_ptr(self.ptr.wrapping_add(376).cast()) }
    }
    #[doc = "0x17c - Otp debuger block7 data register11."]
    #[inline(always)]
    pub const fn blk7_w11(self) -> BLK7_W11 {
        unsafe { <BLK7_W11>::from_ptr(self.ptr.wrapping_add(380).cast()) }
    }
    #[doc = "0x180 - Otp debuger block8 data register1."]
    #[inline(always)]
    pub const fn blk8_w1(self) -> BLK8_W1 {
        unsafe { <BLK8_W1>::from_ptr(self.ptr.wrapping_add(384).cast()) }
    }
    #[doc = "0x184 - Otp debuger block8 data register2."]
    #[inline(always)]
    pub const fn blk8_w2(self) -> BLK8_W2 {
        unsafe { <BLK8_W2>::from_ptr(self.ptr.wrapping_add(388).cast()) }
    }
    #[doc = "0x188 - Otp debuger block8 data register3."]
    #[inline(always)]
    pub const fn blk8_w3(self) -> BLK8_W3 {
        unsafe { <BLK8_W3>::from_ptr(self.ptr.wrapping_add(392).cast()) }
    }
    #[doc = "0x18c - Otp debuger block8 data register4."]
    #[inline(always)]
    pub const fn blk8_w4(self) -> BLK8_W4 {
        unsafe { <BLK8_W4>::from_ptr(self.ptr.wrapping_add(396).cast()) }
    }
    #[doc = "0x190 - Otp debuger block8 data register5."]
    #[inline(always)]
    pub const fn blk8_w5(self) -> BLK8_W5 {
        unsafe { <BLK8_W5>::from_ptr(self.ptr.wrapping_add(400).cast()) }
    }
    #[doc = "0x194 - Otp debuger block8 data register6."]
    #[inline(always)]
    pub const fn blk8_w6(self) -> BLK8_W6 {
        unsafe { <BLK8_W6>::from_ptr(self.ptr.wrapping_add(404).cast()) }
    }
    #[doc = "0x198 - Otp debuger block8 data register7."]
    #[inline(always)]
    pub const fn blk8_w7(self) -> BLK8_W7 {
        unsafe { <BLK8_W7>::from_ptr(self.ptr.wrapping_add(408).cast()) }
    }
    #[doc = "0x19c - Otp debuger block8 data register8."]
    #[inline(always)]
    pub const fn blk8_w8(self) -> BLK8_W8 {
        unsafe { <BLK8_W8>::from_ptr(self.ptr.wrapping_add(412).cast()) }
    }
    #[doc = "0x1a0 - Otp debuger block8 data register9."]
    #[inline(always)]
    pub const fn blk8_w9(self) -> BLK8_W9 {
        unsafe { <BLK8_W9>::from_ptr(self.ptr.wrapping_add(416).cast()) }
    }
    #[doc = "0x1a4 - Otp debuger block8 data register10."]
    #[inline(always)]
    pub const fn blk8_w10(self) -> BLK8_W10 {
        unsafe { <BLK8_W10>::from_ptr(self.ptr.wrapping_add(420).cast()) }
    }
    #[doc = "0x1a8 - Otp debuger block8 data register11."]
    #[inline(always)]
    pub const fn blk8_w11(self) -> BLK8_W11 {
        unsafe { <BLK8_W11>::from_ptr(self.ptr.wrapping_add(424).cast()) }
    }
    #[doc = "0x1ac - Otp debuger block9 data register1."]
    #[inline(always)]
    pub const fn blk9_w1(self) -> BLK9_W1 {
        unsafe { <BLK9_W1>::from_ptr(self.ptr.wrapping_add(428).cast()) }
    }
    #[doc = "0x1b0 - Otp debuger block9 data register2."]
    #[inline(always)]
    pub const fn blk9_w2(self) -> BLK9_W2 {
        unsafe { <BLK9_W2>::from_ptr(self.ptr.wrapping_add(432).cast()) }
    }
    #[doc = "0x1b4 - Otp debuger block9 data register3."]
    #[inline(always)]
    pub const fn blk9_w3(self) -> BLK9_W3 {
        unsafe { <BLK9_W3>::from_ptr(self.ptr.wrapping_add(436).cast()) }
    }
    #[doc = "0x1b8 - Otp debuger block9 data register4."]
    #[inline(always)]
    pub const fn blk9_w4(self) -> BLK9_W4 {
        unsafe { <BLK9_W4>::from_ptr(self.ptr.wrapping_add(440).cast()) }
    }
    #[doc = "0x1bc - Otp debuger block9 data register5."]
    #[inline(always)]
    pub const fn blk9_w5(self) -> BLK9_W5 {
        unsafe { <BLK9_W5>::from_ptr(self.ptr.wrapping_add(444).cast()) }
    }
    #[doc = "0x1c0 - Otp debuger block9 data register6."]
    #[inline(always)]
    pub const fn blk9_w6(self) -> BLK9_W6 {
        unsafe { <BLK9_W6>::from_ptr(self.ptr.wrapping_add(448).cast()) }
    }
    #[doc = "0x1c4 - Otp debuger block9 data register7."]
    #[inline(always)]
    pub const fn blk9_w7(self) -> BLK9_W7 {
        unsafe { <BLK9_W7>::from_ptr(self.ptr.wrapping_add(452).cast()) }
    }
    #[doc = "0x1c8 - Otp debuger block9 data register8."]
    #[inline(always)]
    pub const fn blk9_w8(self) -> BLK9_W8 {
        unsafe { <BLK9_W8>::from_ptr(self.ptr.wrapping_add(456).cast()) }
    }
    #[doc = "0x1cc - Otp debuger block9 data register9."]
    #[inline(always)]
    pub const fn blk9_w9(self) -> BLK9_W9 {
        unsafe { <BLK9_W9>::from_ptr(self.ptr.wrapping_add(460).cast()) }
    }
    #[doc = "0x1d0 - Otp debuger block9 data register10."]
    #[inline(always)]
    pub const fn blk9_w10(self) -> BLK9_W10 {
        unsafe { <BLK9_W10>::from_ptr(self.ptr.wrapping_add(464).cast()) }
    }
    #[doc = "0x1d4 - Otp debuger block9 data register11."]
    #[inline(always)]
    pub const fn blk9_w11(self) -> BLK9_W11 {
        unsafe { <BLK9_W11>::from_ptr(self.ptr.wrapping_add(468).cast()) }
    }
    #[doc = "0x1d8 - Otp debuger block10 data register1."]
    #[inline(always)]
    pub const fn blk10_w1(self) -> BLK10_W1 {
        unsafe { <BLK10_W1>::from_ptr(self.ptr.wrapping_add(472).cast()) }
    }
    #[doc = "0x1dc - Otp debuger block10 data register2."]
    #[inline(always)]
    pub const fn blk10_w2(self) -> BLK10_W2 {
        unsafe { <BLK10_W2>::from_ptr(self.ptr.wrapping_add(476).cast()) }
    }
    #[doc = "0x1e0 - Otp debuger block10 data register3."]
    #[inline(always)]
    pub const fn blk10_w3(self) -> BLK10_W3 {
        unsafe { <BLK10_W3>::from_ptr(self.ptr.wrapping_add(480).cast()) }
    }
    #[doc = "0x1e4 - Otp debuger block10 data register4."]
    #[inline(always)]
    pub const fn blk10_w4(self) -> BLK10_W4 {
        unsafe { <BLK10_W4>::from_ptr(self.ptr.wrapping_add(484).cast()) }
    }
    #[doc = "0x1e8 - Otp debuger block10 data register5."]
    #[inline(always)]
    pub const fn blk10_w5(self) -> BLK10_W5 {
        unsafe { <BLK10_W5>::from_ptr(self.ptr.wrapping_add(488).cast()) }
    }
    #[doc = "0x1ec - Otp debuger block10 data register6."]
    #[inline(always)]
    pub const fn blk10_w6(self) -> BLK10_W6 {
        unsafe { <BLK10_W6>::from_ptr(self.ptr.wrapping_add(492).cast()) }
    }
    #[doc = "0x1f0 - Otp debuger block10 data register7."]
    #[inline(always)]
    pub const fn blk10_w7(self) -> BLK10_W7 {
        unsafe { <BLK10_W7>::from_ptr(self.ptr.wrapping_add(496).cast()) }
    }
    #[doc = "0x1f4 - Otp debuger block10 data register8."]
    #[inline(always)]
    pub const fn blk10_w8(self) -> BLK10_W8 {
        unsafe { <BLK10_W8>::from_ptr(self.ptr.wrapping_add(500).cast()) }
    }
    #[doc = "0x1f8 - Otp debuger block10 data register9."]
    #[inline(always)]
    pub const fn blk10_w9(self) -> BLK10_W9 {
        unsafe { <BLK10_W9>::from_ptr(self.ptr.wrapping_add(504).cast()) }
    }
    #[doc = "0x1fc - Otp debuger block10 data register10."]
    #[inline(always)]
    pub const fn blk10_w10(self) -> BLK10_W10 {
        unsafe { <BLK10_W10>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
    #[doc = "0x200 - Otp debuger block10 data register11."]
    #[inline(always)]
    pub const fn blk10_w11(self) -> BLK10_W11 {
        unsafe { <BLK10_W11>::from_ptr(self.ptr.wrapping_add(512).cast()) }
    }
    #[doc = "0x204 - Otp debuger clk_en configuration register."]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(516).cast()) }
    }
    #[doc = "0x208 - Otp_debuger apb2otp enable configuration register."]
    #[inline(always)]
    pub const fn apb2otp_en(self) -> APB2OTP_EN {
        unsafe { <APB2OTP_EN>::from_ptr(self.ptr.wrapping_add(520).cast()) }
    }
    #[doc = "0x20c - eFuse version register."]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(524).cast()) }
    }
}
#[doc = "Otp debuger block0 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](wr_dis::R)."]
pub type WR_DIS = crate::Reg<wr_dis::WR_DIS_SPEC>;
#[doc = "Otp debuger block0 data register1."]
pub mod wr_dis;
#[doc = "Otp debuger block0 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup1_w1::R)."]
pub type BLK0_BACKUP1_W1 = crate::Reg<blk0_backup1_w1::BLK0_BACKUP1_W1_SPEC>;
#[doc = "Otp debuger block0 data register2."]
pub mod blk0_backup1_w1;
#[doc = "Otp debuger block0 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup1_w2::R)."]
pub type BLK0_BACKUP1_W2 = crate::Reg<blk0_backup1_w2::BLK0_BACKUP1_W2_SPEC>;
#[doc = "Otp debuger block0 data register3."]
pub mod blk0_backup1_w2;
#[doc = "Otp debuger block0 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup1_w3::R)."]
pub type BLK0_BACKUP1_W3 = crate::Reg<blk0_backup1_w3::BLK0_BACKUP1_W3_SPEC>;
#[doc = "Otp debuger block0 data register4."]
pub mod blk0_backup1_w3;
#[doc = "Otp debuger block0 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup1_w4::R)."]
pub type BLK0_BACKUP1_W4 = crate::Reg<blk0_backup1_w4::BLK0_BACKUP1_W4_SPEC>;
#[doc = "Otp debuger block0 data register5."]
pub mod blk0_backup1_w4;
#[doc = "Otp debuger block0 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup1_w5::R)."]
pub type BLK0_BACKUP1_W5 = crate::Reg<blk0_backup1_w5::BLK0_BACKUP1_W5_SPEC>;
#[doc = "Otp debuger block0 data register6."]
pub mod blk0_backup1_w5;
#[doc = "Otp debuger block0 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup2_w1::R)."]
pub type BLK0_BACKUP2_W1 = crate::Reg<blk0_backup2_w1::BLK0_BACKUP2_W1_SPEC>;
#[doc = "Otp debuger block0 data register7."]
pub mod blk0_backup2_w1;
#[doc = "Otp debuger block0 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup2_w2::R)."]
pub type BLK0_BACKUP2_W2 = crate::Reg<blk0_backup2_w2::BLK0_BACKUP2_W2_SPEC>;
#[doc = "Otp debuger block0 data register8."]
pub mod blk0_backup2_w2;
#[doc = "Otp debuger block0 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup2_w3::R)."]
pub type BLK0_BACKUP2_W3 = crate::Reg<blk0_backup2_w3::BLK0_BACKUP2_W3_SPEC>;
#[doc = "Otp debuger block0 data register9."]
pub mod blk0_backup2_w3;
#[doc = "Otp debuger block0 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup2_w4::R)."]
pub type BLK0_BACKUP2_W4 = crate::Reg<blk0_backup2_w4::BLK0_BACKUP2_W4_SPEC>;
#[doc = "Otp debuger block0 data register10."]
pub mod blk0_backup2_w4;
#[doc = "Otp debuger block0 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup2_w5::R)."]
pub type BLK0_BACKUP2_W5 = crate::Reg<blk0_backup2_w5::BLK0_BACKUP2_W5_SPEC>;
#[doc = "Otp debuger block0 data register11."]
pub mod blk0_backup2_w5;
#[doc = "Otp debuger block0 data register12.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup3_w1::R)."]
pub type BLK0_BACKUP3_W1 = crate::Reg<blk0_backup3_w1::BLK0_BACKUP3_W1_SPEC>;
#[doc = "Otp debuger block0 data register12."]
pub mod blk0_backup3_w1;
#[doc = "Otp debuger block0 data register13.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup3_w2::R)."]
pub type BLK0_BACKUP3_W2 = crate::Reg<blk0_backup3_w2::BLK0_BACKUP3_W2_SPEC>;
#[doc = "Otp debuger block0 data register13."]
pub mod blk0_backup3_w2;
#[doc = "Otp debuger block0 data register14.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup3_w3::R)."]
pub type BLK0_BACKUP3_W3 = crate::Reg<blk0_backup3_w3::BLK0_BACKUP3_W3_SPEC>;
#[doc = "Otp debuger block0 data register14."]
pub mod blk0_backup3_w3;
#[doc = "Otp debuger block0 data register15.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup3_w4::R)."]
pub type BLK0_BACKUP3_W4 = crate::Reg<blk0_backup3_w4::BLK0_BACKUP3_W4_SPEC>;
#[doc = "Otp debuger block0 data register15."]
pub mod blk0_backup3_w4;
#[doc = "Otp debuger block0 data register16.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup3_w5::R)."]
pub type BLK0_BACKUP3_W5 = crate::Reg<blk0_backup3_w5::BLK0_BACKUP3_W5_SPEC>;
#[doc = "Otp debuger block0 data register16."]
pub mod blk0_backup3_w5;
#[doc = "Otp debuger block0 data register17.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup4_w1::R)."]
pub type BLK0_BACKUP4_W1 = crate::Reg<blk0_backup4_w1::BLK0_BACKUP4_W1_SPEC>;
#[doc = "Otp debuger block0 data register17."]
pub mod blk0_backup4_w1;
#[doc = "Otp debuger block0 data register18.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup4_w2::R)."]
pub type BLK0_BACKUP4_W2 = crate::Reg<blk0_backup4_w2::BLK0_BACKUP4_W2_SPEC>;
#[doc = "Otp debuger block0 data register18."]
pub mod blk0_backup4_w2;
#[doc = "Otp debuger block0 data register19.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup4_w3::R)."]
pub type BLK0_BACKUP4_W3 = crate::Reg<blk0_backup4_w3::BLK0_BACKUP4_W3_SPEC>;
#[doc = "Otp debuger block0 data register19."]
pub mod blk0_backup4_w3;
#[doc = "Otp debuger block0 data register20.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup4_w4::R)."]
pub type BLK0_BACKUP4_W4 = crate::Reg<blk0_backup4_w4::BLK0_BACKUP4_W4_SPEC>;
#[doc = "Otp debuger block0 data register20."]
pub mod blk0_backup4_w4;
#[doc = "Otp debuger block0 data register21.\n\nRead-only, reset value `0`. Fields: [`R`](blk0_backup4_w5::R)."]
pub type BLK0_BACKUP4_W5 = crate::Reg<blk0_backup4_w5::BLK0_BACKUP4_W5_SPEC>;
#[doc = "Otp debuger block0 data register21."]
pub mod blk0_backup4_w5;
#[doc = "Otp debuger block1 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w1::R)."]
pub type BLK1_W1 = crate::Reg<blk1_w1::BLK1_W1_SPEC>;
#[doc = "Otp debuger block1 data register1."]
pub mod blk1_w1;
#[doc = "Otp debuger block1 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w2::R)."]
pub type BLK1_W2 = crate::Reg<blk1_w2::BLK1_W2_SPEC>;
#[doc = "Otp debuger block1 data register2."]
pub mod blk1_w2;
#[doc = "Otp debuger block1 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w3::R)."]
pub type BLK1_W3 = crate::Reg<blk1_w3::BLK1_W3_SPEC>;
#[doc = "Otp debuger block1 data register3."]
pub mod blk1_w3;
#[doc = "Otp debuger block1 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w4::R)."]
pub type BLK1_W4 = crate::Reg<blk1_w4::BLK1_W4_SPEC>;
#[doc = "Otp debuger block1 data register4."]
pub mod blk1_w4;
#[doc = "Otp debuger block1 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w5::R)."]
pub type BLK1_W5 = crate::Reg<blk1_w5::BLK1_W5_SPEC>;
#[doc = "Otp debuger block1 data register5."]
pub mod blk1_w5;
#[doc = "Otp debuger block1 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w6::R)."]
pub type BLK1_W6 = crate::Reg<blk1_w6::BLK1_W6_SPEC>;
#[doc = "Otp debuger block1 data register6."]
pub mod blk1_w6;
#[doc = "Otp debuger block1 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w7::R)."]
pub type BLK1_W7 = crate::Reg<blk1_w7::BLK1_W7_SPEC>;
#[doc = "Otp debuger block1 data register7."]
pub mod blk1_w7;
#[doc = "Otp debuger block1 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w8::R)."]
pub type BLK1_W8 = crate::Reg<blk1_w8::BLK1_W8_SPEC>;
#[doc = "Otp debuger block1 data register8."]
pub mod blk1_w8;
#[doc = "Otp debuger block1 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk1_w9::R)."]
pub type BLK1_W9 = crate::Reg<blk1_w9::BLK1_W9_SPEC>;
#[doc = "Otp debuger block1 data register9."]
pub mod blk1_w9;
#[doc = "Otp debuger block2 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w1::R)."]
pub type BLK2_W1 = crate::Reg<blk2_w1::BLK2_W1_SPEC>;
#[doc = "Otp debuger block2 data register1."]
pub mod blk2_w1;
#[doc = "Otp debuger block2 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w2::R)."]
pub type BLK2_W2 = crate::Reg<blk2_w2::BLK2_W2_SPEC>;
#[doc = "Otp debuger block2 data register2."]
pub mod blk2_w2;
#[doc = "Otp debuger block2 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w3::R)."]
pub type BLK2_W3 = crate::Reg<blk2_w3::BLK2_W3_SPEC>;
#[doc = "Otp debuger block2 data register3."]
pub mod blk2_w3;
#[doc = "Otp debuger block2 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w4::R)."]
pub type BLK2_W4 = crate::Reg<blk2_w4::BLK2_W4_SPEC>;
#[doc = "Otp debuger block2 data register4."]
pub mod blk2_w4;
#[doc = "Otp debuger block2 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w5::R)."]
pub type BLK2_W5 = crate::Reg<blk2_w5::BLK2_W5_SPEC>;
#[doc = "Otp debuger block2 data register5."]
pub mod blk2_w5;
#[doc = "Otp debuger block2 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w6::R)."]
pub type BLK2_W6 = crate::Reg<blk2_w6::BLK2_W6_SPEC>;
#[doc = "Otp debuger block2 data register6."]
pub mod blk2_w6;
#[doc = "Otp debuger block2 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w7::R)."]
pub type BLK2_W7 = crate::Reg<blk2_w7::BLK2_W7_SPEC>;
#[doc = "Otp debuger block2 data register7."]
pub mod blk2_w7;
#[doc = "Otp debuger block2 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w8::R)."]
pub type BLK2_W8 = crate::Reg<blk2_w8::BLK2_W8_SPEC>;
#[doc = "Otp debuger block2 data register8."]
pub mod blk2_w8;
#[doc = "Otp debuger block2 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w9::R)."]
pub type BLK2_W9 = crate::Reg<blk2_w9::BLK2_W9_SPEC>;
#[doc = "Otp debuger block2 data register9."]
pub mod blk2_w9;
#[doc = "Otp debuger block2 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w10::R)."]
pub type BLK2_W10 = crate::Reg<blk2_w10::BLK2_W10_SPEC>;
#[doc = "Otp debuger block2 data register10."]
pub mod blk2_w10;
#[doc = "Otp debuger block2 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk2_w11::R)."]
pub type BLK2_W11 = crate::Reg<blk2_w11::BLK2_W11_SPEC>;
#[doc = "Otp debuger block2 data register11."]
pub mod blk2_w11;
#[doc = "Otp debuger block3 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w1::R)."]
pub type BLK3_W1 = crate::Reg<blk3_w1::BLK3_W1_SPEC>;
#[doc = "Otp debuger block3 data register1."]
pub mod blk3_w1;
#[doc = "Otp debuger block3 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w2::R)."]
pub type BLK3_W2 = crate::Reg<blk3_w2::BLK3_W2_SPEC>;
#[doc = "Otp debuger block3 data register2."]
pub mod blk3_w2;
#[doc = "Otp debuger block3 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w3::R)."]
pub type BLK3_W3 = crate::Reg<blk3_w3::BLK3_W3_SPEC>;
#[doc = "Otp debuger block3 data register3."]
pub mod blk3_w3;
#[doc = "Otp debuger block3 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w4::R)."]
pub type BLK3_W4 = crate::Reg<blk3_w4::BLK3_W4_SPEC>;
#[doc = "Otp debuger block3 data register4."]
pub mod blk3_w4;
#[doc = "Otp debuger block3 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w5::R)."]
pub type BLK3_W5 = crate::Reg<blk3_w5::BLK3_W5_SPEC>;
#[doc = "Otp debuger block3 data register5."]
pub mod blk3_w5;
#[doc = "Otp debuger block3 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w6::R)."]
pub type BLK3_W6 = crate::Reg<blk3_w6::BLK3_W6_SPEC>;
#[doc = "Otp debuger block3 data register6."]
pub mod blk3_w6;
#[doc = "Otp debuger block3 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w7::R)."]
pub type BLK3_W7 = crate::Reg<blk3_w7::BLK3_W7_SPEC>;
#[doc = "Otp debuger block3 data register7."]
pub mod blk3_w7;
#[doc = "Otp debuger block3 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w8::R)."]
pub type BLK3_W8 = crate::Reg<blk3_w8::BLK3_W8_SPEC>;
#[doc = "Otp debuger block3 data register8."]
pub mod blk3_w8;
#[doc = "Otp debuger block3 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w9::R)."]
pub type BLK3_W9 = crate::Reg<blk3_w9::BLK3_W9_SPEC>;
#[doc = "Otp debuger block3 data register9."]
pub mod blk3_w9;
#[doc = "Otp debuger block3 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w10::R)."]
pub type BLK3_W10 = crate::Reg<blk3_w10::BLK3_W10_SPEC>;
#[doc = "Otp debuger block3 data register10."]
pub mod blk3_w10;
#[doc = "Otp debuger block3 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk3_w11::R)."]
pub type BLK3_W11 = crate::Reg<blk3_w11::BLK3_W11_SPEC>;
#[doc = "Otp debuger block3 data register11."]
pub mod blk3_w11;
#[doc = "Otp debuger block4 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w1::R)."]
pub type BLK4_W1 = crate::Reg<blk4_w1::BLK4_W1_SPEC>;
#[doc = "Otp debuger block4 data register1."]
pub mod blk4_w1;
#[doc = "Otp debuger block4 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w2::R)."]
pub type BLK4_W2 = crate::Reg<blk4_w2::BLK4_W2_SPEC>;
#[doc = "Otp debuger block4 data register2."]
pub mod blk4_w2;
#[doc = "Otp debuger block4 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w3::R)."]
pub type BLK4_W3 = crate::Reg<blk4_w3::BLK4_W3_SPEC>;
#[doc = "Otp debuger block4 data register3."]
pub mod blk4_w3;
#[doc = "Otp debuger block4 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w4::R)."]
pub type BLK4_W4 = crate::Reg<blk4_w4::BLK4_W4_SPEC>;
#[doc = "Otp debuger block4 data register4."]
pub mod blk4_w4;
#[doc = "Otp debuger block4 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w5::R)."]
pub type BLK4_W5 = crate::Reg<blk4_w5::BLK4_W5_SPEC>;
#[doc = "Otp debuger block4 data register5."]
pub mod blk4_w5;
#[doc = "Otp debuger block4 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w6::R)."]
pub type BLK4_W6 = crate::Reg<blk4_w6::BLK4_W6_SPEC>;
#[doc = "Otp debuger block4 data register6."]
pub mod blk4_w6;
#[doc = "Otp debuger block4 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w7::R)."]
pub type BLK4_W7 = crate::Reg<blk4_w7::BLK4_W7_SPEC>;
#[doc = "Otp debuger block4 data register7."]
pub mod blk4_w7;
#[doc = "Otp debuger block4 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w8::R)."]
pub type BLK4_W8 = crate::Reg<blk4_w8::BLK4_W8_SPEC>;
#[doc = "Otp debuger block4 data register8."]
pub mod blk4_w8;
#[doc = "Otp debuger block4 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w9::R)."]
pub type BLK4_W9 = crate::Reg<blk4_w9::BLK4_W9_SPEC>;
#[doc = "Otp debuger block4 data register9."]
pub mod blk4_w9;
#[doc = "Otp debuger block4 data registe10.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w10::R)."]
pub type BLK4_W10 = crate::Reg<blk4_w10::BLK4_W10_SPEC>;
#[doc = "Otp debuger block4 data registe10."]
pub mod blk4_w10;
#[doc = "Otp debuger block4 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk4_w11::R)."]
pub type BLK4_W11 = crate::Reg<blk4_w11::BLK4_W11_SPEC>;
#[doc = "Otp debuger block4 data register11."]
pub mod blk4_w11;
#[doc = "Otp debuger block5 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w1::R)."]
pub type BLK5_W1 = crate::Reg<blk5_w1::BLK5_W1_SPEC>;
#[doc = "Otp debuger block5 data register1."]
pub mod blk5_w1;
#[doc = "Otp debuger block5 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w2::R)."]
pub type BLK5_W2 = crate::Reg<blk5_w2::BLK5_W2_SPEC>;
#[doc = "Otp debuger block5 data register2."]
pub mod blk5_w2;
#[doc = "Otp debuger block5 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w3::R)."]
pub type BLK5_W3 = crate::Reg<blk5_w3::BLK5_W3_SPEC>;
#[doc = "Otp debuger block5 data register3."]
pub mod blk5_w3;
#[doc = "Otp debuger block5 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w4::R)."]
pub type BLK5_W4 = crate::Reg<blk5_w4::BLK5_W4_SPEC>;
#[doc = "Otp debuger block5 data register4."]
pub mod blk5_w4;
#[doc = "Otp debuger block5 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w5::R)."]
pub type BLK5_W5 = crate::Reg<blk5_w5::BLK5_W5_SPEC>;
#[doc = "Otp debuger block5 data register5."]
pub mod blk5_w5;
#[doc = "Otp debuger block5 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w6::R)."]
pub type BLK5_W6 = crate::Reg<blk5_w6::BLK5_W6_SPEC>;
#[doc = "Otp debuger block5 data register6."]
pub mod blk5_w6;
#[doc = "Otp debuger block5 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w7::R)."]
pub type BLK5_W7 = crate::Reg<blk5_w7::BLK5_W7_SPEC>;
#[doc = "Otp debuger block5 data register7."]
pub mod blk5_w7;
#[doc = "Otp debuger block5 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w8::R)."]
pub type BLK5_W8 = crate::Reg<blk5_w8::BLK5_W8_SPEC>;
#[doc = "Otp debuger block5 data register8."]
pub mod blk5_w8;
#[doc = "Otp debuger block5 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w9::R)."]
pub type BLK5_W9 = crate::Reg<blk5_w9::BLK5_W9_SPEC>;
#[doc = "Otp debuger block5 data register9."]
pub mod blk5_w9;
#[doc = "Otp debuger block5 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w10::R)."]
pub type BLK5_W10 = crate::Reg<blk5_w10::BLK5_W10_SPEC>;
#[doc = "Otp debuger block5 data register10."]
pub mod blk5_w10;
#[doc = "Otp debuger block5 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk5_w11::R)."]
pub type BLK5_W11 = crate::Reg<blk5_w11::BLK5_W11_SPEC>;
#[doc = "Otp debuger block5 data register11."]
pub mod blk5_w11;
#[doc = "Otp debuger block6 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w1::R)."]
pub type BLK6_W1 = crate::Reg<blk6_w1::BLK6_W1_SPEC>;
#[doc = "Otp debuger block6 data register1."]
pub mod blk6_w1;
#[doc = "Otp debuger block6 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w2::R)."]
pub type BLK6_W2 = crate::Reg<blk6_w2::BLK6_W2_SPEC>;
#[doc = "Otp debuger block6 data register2."]
pub mod blk6_w2;
#[doc = "Otp debuger block6 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w3::R)."]
pub type BLK6_W3 = crate::Reg<blk6_w3::BLK6_W3_SPEC>;
#[doc = "Otp debuger block6 data register3."]
pub mod blk6_w3;
#[doc = "Otp debuger block6 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w4::R)."]
pub type BLK6_W4 = crate::Reg<blk6_w4::BLK6_W4_SPEC>;
#[doc = "Otp debuger block6 data register4."]
pub mod blk6_w4;
#[doc = "Otp debuger block6 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w5::R)."]
pub type BLK6_W5 = crate::Reg<blk6_w5::BLK6_W5_SPEC>;
#[doc = "Otp debuger block6 data register5."]
pub mod blk6_w5;
#[doc = "Otp debuger block6 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w6::R)."]
pub type BLK6_W6 = crate::Reg<blk6_w6::BLK6_W6_SPEC>;
#[doc = "Otp debuger block6 data register6."]
pub mod blk6_w6;
#[doc = "Otp debuger block6 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w7::R)."]
pub type BLK6_W7 = crate::Reg<blk6_w7::BLK6_W7_SPEC>;
#[doc = "Otp debuger block6 data register7."]
pub mod blk6_w7;
#[doc = "Otp debuger block6 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w8::R)."]
pub type BLK6_W8 = crate::Reg<blk6_w8::BLK6_W8_SPEC>;
#[doc = "Otp debuger block6 data register8."]
pub mod blk6_w8;
#[doc = "Otp debuger block6 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w9::R)."]
pub type BLK6_W9 = crate::Reg<blk6_w9::BLK6_W9_SPEC>;
#[doc = "Otp debuger block6 data register9."]
pub mod blk6_w9;
#[doc = "Otp debuger block6 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w10::R)."]
pub type BLK6_W10 = crate::Reg<blk6_w10::BLK6_W10_SPEC>;
#[doc = "Otp debuger block6 data register10."]
pub mod blk6_w10;
#[doc = "Otp debuger block6 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk6_w11::R)."]
pub type BLK6_W11 = crate::Reg<blk6_w11::BLK6_W11_SPEC>;
#[doc = "Otp debuger block6 data register11."]
pub mod blk6_w11;
#[doc = "Otp debuger block7 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w1::R)."]
pub type BLK7_W1 = crate::Reg<blk7_w1::BLK7_W1_SPEC>;
#[doc = "Otp debuger block7 data register1."]
pub mod blk7_w1;
#[doc = "Otp debuger block7 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w2::R)."]
pub type BLK7_W2 = crate::Reg<blk7_w2::BLK7_W2_SPEC>;
#[doc = "Otp debuger block7 data register2."]
pub mod blk7_w2;
#[doc = "Otp debuger block7 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w3::R)."]
pub type BLK7_W3 = crate::Reg<blk7_w3::BLK7_W3_SPEC>;
#[doc = "Otp debuger block7 data register3."]
pub mod blk7_w3;
#[doc = "Otp debuger block7 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w4::R)."]
pub type BLK7_W4 = crate::Reg<blk7_w4::BLK7_W4_SPEC>;
#[doc = "Otp debuger block7 data register4."]
pub mod blk7_w4;
#[doc = "Otp debuger block7 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w5::R)."]
pub type BLK7_W5 = crate::Reg<blk7_w5::BLK7_W5_SPEC>;
#[doc = "Otp debuger block7 data register5."]
pub mod blk7_w5;
#[doc = "Otp debuger block7 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w6::R)."]
pub type BLK7_W6 = crate::Reg<blk7_w6::BLK7_W6_SPEC>;
#[doc = "Otp debuger block7 data register6."]
pub mod blk7_w6;
#[doc = "Otp debuger block7 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w7::R)."]
pub type BLK7_W7 = crate::Reg<blk7_w7::BLK7_W7_SPEC>;
#[doc = "Otp debuger block7 data register7."]
pub mod blk7_w7;
#[doc = "Otp debuger block7 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w8::R)."]
pub type BLK7_W8 = crate::Reg<blk7_w8::BLK7_W8_SPEC>;
#[doc = "Otp debuger block7 data register8."]
pub mod blk7_w8;
#[doc = "Otp debuger block7 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w9::R)."]
pub type BLK7_W9 = crate::Reg<blk7_w9::BLK7_W9_SPEC>;
#[doc = "Otp debuger block7 data register9."]
pub mod blk7_w9;
#[doc = "Otp debuger block7 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w10::R)."]
pub type BLK7_W10 = crate::Reg<blk7_w10::BLK7_W10_SPEC>;
#[doc = "Otp debuger block7 data register10."]
pub mod blk7_w10;
#[doc = "Otp debuger block7 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk7_w11::R)."]
pub type BLK7_W11 = crate::Reg<blk7_w11::BLK7_W11_SPEC>;
#[doc = "Otp debuger block7 data register11."]
pub mod blk7_w11;
#[doc = "Otp debuger block8 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w1::R)."]
pub type BLK8_W1 = crate::Reg<blk8_w1::BLK8_W1_SPEC>;
#[doc = "Otp debuger block8 data register1."]
pub mod blk8_w1;
#[doc = "Otp debuger block8 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w2::R)."]
pub type BLK8_W2 = crate::Reg<blk8_w2::BLK8_W2_SPEC>;
#[doc = "Otp debuger block8 data register2."]
pub mod blk8_w2;
#[doc = "Otp debuger block8 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w3::R)."]
pub type BLK8_W3 = crate::Reg<blk8_w3::BLK8_W3_SPEC>;
#[doc = "Otp debuger block8 data register3."]
pub mod blk8_w3;
#[doc = "Otp debuger block8 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w4::R)."]
pub type BLK8_W4 = crate::Reg<blk8_w4::BLK8_W4_SPEC>;
#[doc = "Otp debuger block8 data register4."]
pub mod blk8_w4;
#[doc = "Otp debuger block8 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w5::R)."]
pub type BLK8_W5 = crate::Reg<blk8_w5::BLK8_W5_SPEC>;
#[doc = "Otp debuger block8 data register5."]
pub mod blk8_w5;
#[doc = "Otp debuger block8 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w6::R)."]
pub type BLK8_W6 = crate::Reg<blk8_w6::BLK8_W6_SPEC>;
#[doc = "Otp debuger block8 data register6."]
pub mod blk8_w6;
#[doc = "Otp debuger block8 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w7::R)."]
pub type BLK8_W7 = crate::Reg<blk8_w7::BLK8_W7_SPEC>;
#[doc = "Otp debuger block8 data register7."]
pub mod blk8_w7;
#[doc = "Otp debuger block8 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w8::R)."]
pub type BLK8_W8 = crate::Reg<blk8_w8::BLK8_W8_SPEC>;
#[doc = "Otp debuger block8 data register8."]
pub mod blk8_w8;
#[doc = "Otp debuger block8 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w9::R)."]
pub type BLK8_W9 = crate::Reg<blk8_w9::BLK8_W9_SPEC>;
#[doc = "Otp debuger block8 data register9."]
pub mod blk8_w9;
#[doc = "Otp debuger block8 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w10::R)."]
pub type BLK8_W10 = crate::Reg<blk8_w10::BLK8_W10_SPEC>;
#[doc = "Otp debuger block8 data register10."]
pub mod blk8_w10;
#[doc = "Otp debuger block8 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk8_w11::R)."]
pub type BLK8_W11 = crate::Reg<blk8_w11::BLK8_W11_SPEC>;
#[doc = "Otp debuger block8 data register11."]
pub mod blk8_w11;
#[doc = "Otp debuger block9 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w1::R)."]
pub type BLK9_W1 = crate::Reg<blk9_w1::BLK9_W1_SPEC>;
#[doc = "Otp debuger block9 data register1."]
pub mod blk9_w1;
#[doc = "Otp debuger block9 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w2::R)."]
pub type BLK9_W2 = crate::Reg<blk9_w2::BLK9_W2_SPEC>;
#[doc = "Otp debuger block9 data register2."]
pub mod blk9_w2;
#[doc = "Otp debuger block9 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w3::R)."]
pub type BLK9_W3 = crate::Reg<blk9_w3::BLK9_W3_SPEC>;
#[doc = "Otp debuger block9 data register3."]
pub mod blk9_w3;
#[doc = "Otp debuger block9 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w4::R)."]
pub type BLK9_W4 = crate::Reg<blk9_w4::BLK9_W4_SPEC>;
#[doc = "Otp debuger block9 data register4."]
pub mod blk9_w4;
#[doc = "Otp debuger block9 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w5::R)."]
pub type BLK9_W5 = crate::Reg<blk9_w5::BLK9_W5_SPEC>;
#[doc = "Otp debuger block9 data register5."]
pub mod blk9_w5;
#[doc = "Otp debuger block9 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w6::R)."]
pub type BLK9_W6 = crate::Reg<blk9_w6::BLK9_W6_SPEC>;
#[doc = "Otp debuger block9 data register6."]
pub mod blk9_w6;
#[doc = "Otp debuger block9 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w7::R)."]
pub type BLK9_W7 = crate::Reg<blk9_w7::BLK9_W7_SPEC>;
#[doc = "Otp debuger block9 data register7."]
pub mod blk9_w7;
#[doc = "Otp debuger block9 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w8::R)."]
pub type BLK9_W8 = crate::Reg<blk9_w8::BLK9_W8_SPEC>;
#[doc = "Otp debuger block9 data register8."]
pub mod blk9_w8;
#[doc = "Otp debuger block9 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w9::R)."]
pub type BLK9_W9 = crate::Reg<blk9_w9::BLK9_W9_SPEC>;
#[doc = "Otp debuger block9 data register9."]
pub mod blk9_w9;
#[doc = "Otp debuger block9 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w10::R)."]
pub type BLK9_W10 = crate::Reg<blk9_w10::BLK9_W10_SPEC>;
#[doc = "Otp debuger block9 data register10."]
pub mod blk9_w10;
#[doc = "Otp debuger block9 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk9_w11::R)."]
pub type BLK9_W11 = crate::Reg<blk9_w11::BLK9_W11_SPEC>;
#[doc = "Otp debuger block9 data register11."]
pub mod blk9_w11;
#[doc = "Otp debuger block10 data register1.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w1::R)."]
pub type BLK10_W1 = crate::Reg<blk10_w1::BLK10_W1_SPEC>;
#[doc = "Otp debuger block10 data register1."]
pub mod blk10_w1;
#[doc = "Otp debuger block10 data register2.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w2::R)."]
pub type BLK10_W2 = crate::Reg<blk10_w2::BLK10_W2_SPEC>;
#[doc = "Otp debuger block10 data register2."]
pub mod blk10_w2;
#[doc = "Otp debuger block10 data register3.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w3::R)."]
pub type BLK10_W3 = crate::Reg<blk10_w3::BLK10_W3_SPEC>;
#[doc = "Otp debuger block10 data register3."]
pub mod blk10_w3;
#[doc = "Otp debuger block10 data register4.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w4::R)."]
pub type BLK10_W4 = crate::Reg<blk10_w4::BLK10_W4_SPEC>;
#[doc = "Otp debuger block10 data register4."]
pub mod blk10_w4;
#[doc = "Otp debuger block10 data register5.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w5::R)."]
pub type BLK10_W5 = crate::Reg<blk10_w5::BLK10_W5_SPEC>;
#[doc = "Otp debuger block10 data register5."]
pub mod blk10_w5;
#[doc = "Otp debuger block10 data register6.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w6::R)."]
pub type BLK10_W6 = crate::Reg<blk10_w6::BLK10_W6_SPEC>;
#[doc = "Otp debuger block10 data register6."]
pub mod blk10_w6;
#[doc = "Otp debuger block10 data register7.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w7::R)."]
pub type BLK10_W7 = crate::Reg<blk10_w7::BLK10_W7_SPEC>;
#[doc = "Otp debuger block10 data register7."]
pub mod blk10_w7;
#[doc = "Otp debuger block10 data register8.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w8::R)."]
pub type BLK10_W8 = crate::Reg<blk10_w8::BLK10_W8_SPEC>;
#[doc = "Otp debuger block10 data register8."]
pub mod blk10_w8;
#[doc = "Otp debuger block10 data register9.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w9::R)."]
pub type BLK10_W9 = crate::Reg<blk10_w9::BLK10_W9_SPEC>;
#[doc = "Otp debuger block10 data register9."]
pub mod blk10_w9;
#[doc = "Otp debuger block10 data register10.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w10::R)."]
pub type BLK10_W10 = crate::Reg<blk10_w10::BLK10_W10_SPEC>;
#[doc = "Otp debuger block10 data register10."]
pub mod blk10_w10;
#[doc = "Otp debuger block10 data register11.\n\nRead-only, reset value `0`. Fields: [`R`](blk10_w11::R)."]
pub type BLK10_W11 = crate::Reg<blk10_w11::BLK10_W11_SPEC>;
#[doc = "Otp debuger block10 data register11."]
pub mod blk10_w11;
#[doc = "Otp debuger clk_en configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = "Otp debuger clk_en configuration register."]
pub mod clk;
#[doc = "Otp_debuger apb2otp enable configuration register.\n\nRead-write, reset value `0`. Fields: [`R`](apb2otp_en::R), [`W`](apb2otp_en::W)."]
pub type APB2OTP_EN = crate::Reg<apb2otp_en::APB2OTP_EN_SPEC>;
#[doc = "Otp_debuger apb2otp enable configuration register."]
pub mod apb2otp_en;
pub use crate::aes::{date, DATE};
