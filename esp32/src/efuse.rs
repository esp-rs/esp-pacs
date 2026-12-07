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
    pub const fn blk0_rdata0(self) -> BLK0_RDATA0 {
        unsafe { <BLK0_RDATA0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - "]
    #[inline(always)]
    pub const fn blk0_rdata1(self) -> BLK0_RDATA1 {
        unsafe { <BLK0_RDATA1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - "]
    #[inline(always)]
    pub const fn blk0_rdata2(self) -> BLK0_RDATA2 {
        unsafe { <BLK0_RDATA2>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - "]
    #[inline(always)]
    pub const fn blk0_rdata3(self) -> BLK0_RDATA3 {
        unsafe { <BLK0_RDATA3>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - "]
    #[inline(always)]
    pub const fn blk0_rdata4(self) -> BLK0_RDATA4 {
        unsafe { <BLK0_RDATA4>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - "]
    #[inline(always)]
    pub const fn blk0_rdata5(self) -> BLK0_RDATA5 {
        unsafe { <BLK0_RDATA5>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - "]
    #[inline(always)]
    pub const fn blk0_rdata6(self) -> BLK0_RDATA6 {
        unsafe { <BLK0_RDATA6>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - "]
    #[inline(always)]
    pub const fn blk0_wdata0(self) -> BLK0_WDATA0 {
        unsafe { <BLK0_WDATA0>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - "]
    #[inline(always)]
    pub const fn blk0_wdata1(self) -> BLK0_WDATA1 {
        unsafe { <BLK0_WDATA1>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - "]
    #[inline(always)]
    pub const fn blk0_wdata2(self) -> BLK0_WDATA2 {
        unsafe { <BLK0_WDATA2>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - "]
    #[inline(always)]
    pub const fn blk0_wdata3(self) -> BLK0_WDATA3 {
        unsafe { <BLK0_WDATA3>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - "]
    #[inline(always)]
    pub const fn blk0_wdata4(self) -> BLK0_WDATA4 {
        unsafe { <BLK0_WDATA4>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - "]
    #[inline(always)]
    pub const fn blk0_wdata5(self) -> BLK0_WDATA5 {
        unsafe { <BLK0_WDATA5>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - "]
    #[inline(always)]
    pub const fn blk0_wdata6(self) -> BLK0_WDATA6 {
        unsafe { <BLK0_WDATA6>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - "]
    #[inline(always)]
    pub const fn blk1_rdata0(self) -> BLK1_RDATA0 {
        unsafe { <BLK1_RDATA0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - "]
    #[inline(always)]
    pub const fn blk1_rdata1(self) -> BLK1_RDATA1 {
        unsafe { <BLK1_RDATA1>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - "]
    #[inline(always)]
    pub const fn blk1_rdata2(self) -> BLK1_RDATA2 {
        unsafe { <BLK1_RDATA2>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - "]
    #[inline(always)]
    pub const fn blk1_rdata3(self) -> BLK1_RDATA3 {
        unsafe { <BLK1_RDATA3>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - "]
    #[inline(always)]
    pub const fn blk1_rdata4(self) -> BLK1_RDATA4 {
        unsafe { <BLK1_RDATA4>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x4c - "]
    #[inline(always)]
    pub const fn blk1_rdata5(self) -> BLK1_RDATA5 {
        unsafe { <BLK1_RDATA5>::from_ptr(self.ptr.wrapping_add(76).cast()) }
    }
    #[doc = "0x50 - "]
    #[inline(always)]
    pub const fn blk1_rdata6(self) -> BLK1_RDATA6 {
        unsafe { <BLK1_RDATA6>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - "]
    #[inline(always)]
    pub const fn blk1_rdata7(self) -> BLK1_RDATA7 {
        unsafe { <BLK1_RDATA7>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - "]
    #[inline(always)]
    pub const fn blk2_rdata0(self) -> BLK2_RDATA0 {
        unsafe { <BLK2_RDATA0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x5c - "]
    #[inline(always)]
    pub const fn blk2_rdata1(self) -> BLK2_RDATA1 {
        unsafe { <BLK2_RDATA1>::from_ptr(self.ptr.wrapping_add(92).cast()) }
    }
    #[doc = "0x60 - "]
    #[inline(always)]
    pub const fn blk2_rdata2(self) -> BLK2_RDATA2 {
        unsafe { <BLK2_RDATA2>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - "]
    #[inline(always)]
    pub const fn blk2_rdata3(self) -> BLK2_RDATA3 {
        unsafe { <BLK2_RDATA3>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x68 - "]
    #[inline(always)]
    pub const fn blk2_rdata4(self) -> BLK2_RDATA4 {
        unsafe { <BLK2_RDATA4>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x6c - "]
    #[inline(always)]
    pub const fn blk2_rdata5(self) -> BLK2_RDATA5 {
        unsafe { <BLK2_RDATA5>::from_ptr(self.ptr.wrapping_add(108).cast()) }
    }
    #[doc = "0x70 - "]
    #[inline(always)]
    pub const fn blk2_rdata6(self) -> BLK2_RDATA6 {
        unsafe { <BLK2_RDATA6>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - "]
    #[inline(always)]
    pub const fn blk2_rdata7(self) -> BLK2_RDATA7 {
        unsafe { <BLK2_RDATA7>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - "]
    #[inline(always)]
    pub const fn blk3_rdata0(self) -> BLK3_RDATA0 {
        unsafe { <BLK3_RDATA0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - "]
    #[inline(always)]
    pub const fn blk3_rdata1(self) -> BLK3_RDATA1 {
        unsafe { <BLK3_RDATA1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - "]
    #[inline(always)]
    pub const fn blk3_rdata2(self) -> BLK3_RDATA2 {
        unsafe { <BLK3_RDATA2>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - "]
    #[inline(always)]
    pub const fn blk3_rdata3(self) -> BLK3_RDATA3 {
        unsafe { <BLK3_RDATA3>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - "]
    #[inline(always)]
    pub const fn blk3_rdata4(self) -> BLK3_RDATA4 {
        unsafe { <BLK3_RDATA4>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - "]
    #[inline(always)]
    pub const fn blk3_rdata5(self) -> BLK3_RDATA5 {
        unsafe { <BLK3_RDATA5>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - "]
    #[inline(always)]
    pub const fn blk3_rdata6(self) -> BLK3_RDATA6 {
        unsafe { <BLK3_RDATA6>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - "]
    #[inline(always)]
    pub const fn blk3_rdata7(self) -> BLK3_RDATA7 {
        unsafe { <BLK3_RDATA7>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - "]
    #[inline(always)]
    pub const fn blk1_wdata0(self) -> BLK1_WDATA0 {
        unsafe { <BLK1_WDATA0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - "]
    #[inline(always)]
    pub const fn blk1_wdata1(self) -> BLK1_WDATA1 {
        unsafe { <BLK1_WDATA1>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
    #[doc = "0xa0 - "]
    #[inline(always)]
    pub const fn blk1_wdata2(self) -> BLK1_WDATA2 {
        unsafe { <BLK1_WDATA2>::from_ptr(self.ptr.wrapping_add(160).cast()) }
    }
    #[doc = "0xa4 - "]
    #[inline(always)]
    pub const fn blk1_wdata3(self) -> BLK1_WDATA3 {
        unsafe { <BLK1_WDATA3>::from_ptr(self.ptr.wrapping_add(164).cast()) }
    }
    #[doc = "0xa8 - "]
    #[inline(always)]
    pub const fn blk1_wdata4(self) -> BLK1_WDATA4 {
        unsafe { <BLK1_WDATA4>::from_ptr(self.ptr.wrapping_add(168).cast()) }
    }
    #[doc = "0xac - "]
    #[inline(always)]
    pub const fn blk1_wdata5(self) -> BLK1_WDATA5 {
        unsafe { <BLK1_WDATA5>::from_ptr(self.ptr.wrapping_add(172).cast()) }
    }
    #[doc = "0xb0 - "]
    #[inline(always)]
    pub const fn blk1_wdata6(self) -> BLK1_WDATA6 {
        unsafe { <BLK1_WDATA6>::from_ptr(self.ptr.wrapping_add(176).cast()) }
    }
    #[doc = "0xb4 - "]
    #[inline(always)]
    pub const fn blk1_wdata7(self) -> BLK1_WDATA7 {
        unsafe { <BLK1_WDATA7>::from_ptr(self.ptr.wrapping_add(180).cast()) }
    }
    #[doc = "0xb8 - "]
    #[inline(always)]
    pub const fn blk2_wdata0(self) -> BLK2_WDATA0 {
        unsafe { <BLK2_WDATA0>::from_ptr(self.ptr.wrapping_add(184).cast()) }
    }
    #[doc = "0xbc - "]
    #[inline(always)]
    pub const fn blk2_wdata1(self) -> BLK2_WDATA1 {
        unsafe { <BLK2_WDATA1>::from_ptr(self.ptr.wrapping_add(188).cast()) }
    }
    #[doc = "0xc0 - "]
    #[inline(always)]
    pub const fn blk2_wdata2(self) -> BLK2_WDATA2 {
        unsafe { <BLK2_WDATA2>::from_ptr(self.ptr.wrapping_add(192).cast()) }
    }
    #[doc = "0xc4 - "]
    #[inline(always)]
    pub const fn blk2_wdata3(self) -> BLK2_WDATA3 {
        unsafe { <BLK2_WDATA3>::from_ptr(self.ptr.wrapping_add(196).cast()) }
    }
    #[doc = "0xc8 - "]
    #[inline(always)]
    pub const fn blk2_wdata4(self) -> BLK2_WDATA4 {
        unsafe { <BLK2_WDATA4>::from_ptr(self.ptr.wrapping_add(200).cast()) }
    }
    #[doc = "0xcc - "]
    #[inline(always)]
    pub const fn blk2_wdata5(self) -> BLK2_WDATA5 {
        unsafe { <BLK2_WDATA5>::from_ptr(self.ptr.wrapping_add(204).cast()) }
    }
    #[doc = "0xd0 - "]
    #[inline(always)]
    pub const fn blk2_wdata6(self) -> BLK2_WDATA6 {
        unsafe { <BLK2_WDATA6>::from_ptr(self.ptr.wrapping_add(208).cast()) }
    }
    #[doc = "0xd4 - "]
    #[inline(always)]
    pub const fn blk2_wdata7(self) -> BLK2_WDATA7 {
        unsafe { <BLK2_WDATA7>::from_ptr(self.ptr.wrapping_add(212).cast()) }
    }
    #[doc = "0xd8 - "]
    #[inline(always)]
    pub const fn blk3_wdata0(self) -> BLK3_WDATA0 {
        unsafe { <BLK3_WDATA0>::from_ptr(self.ptr.wrapping_add(216).cast()) }
    }
    #[doc = "0xdc - "]
    #[inline(always)]
    pub const fn blk3_wdata1(self) -> BLK3_WDATA1 {
        unsafe { <BLK3_WDATA1>::from_ptr(self.ptr.wrapping_add(220).cast()) }
    }
    #[doc = "0xe0 - "]
    #[inline(always)]
    pub const fn blk3_wdata2(self) -> BLK3_WDATA2 {
        unsafe { <BLK3_WDATA2>::from_ptr(self.ptr.wrapping_add(224).cast()) }
    }
    #[doc = "0xe4 - "]
    #[inline(always)]
    pub const fn blk3_wdata3(self) -> BLK3_WDATA3 {
        unsafe { <BLK3_WDATA3>::from_ptr(self.ptr.wrapping_add(228).cast()) }
    }
    #[doc = "0xe8 - "]
    #[inline(always)]
    pub const fn blk3_wdata4(self) -> BLK3_WDATA4 {
        unsafe { <BLK3_WDATA4>::from_ptr(self.ptr.wrapping_add(232).cast()) }
    }
    #[doc = "0xec - "]
    #[inline(always)]
    pub const fn blk3_wdata5(self) -> BLK3_WDATA5 {
        unsafe { <BLK3_WDATA5>::from_ptr(self.ptr.wrapping_add(236).cast()) }
    }
    #[doc = "0xf0 - "]
    #[inline(always)]
    pub const fn blk3_wdata6(self) -> BLK3_WDATA6 {
        unsafe { <BLK3_WDATA6>::from_ptr(self.ptr.wrapping_add(240).cast()) }
    }
    #[doc = "0xf4 - "]
    #[inline(always)]
    pub const fn blk3_wdata7(self) -> BLK3_WDATA7 {
        unsafe { <BLK3_WDATA7>::from_ptr(self.ptr.wrapping_add(244).cast()) }
    }
    #[doc = "0xf8 - "]
    #[inline(always)]
    pub const fn clk(self) -> CLK {
        unsafe { <CLK>::from_ptr(self.ptr.wrapping_add(248).cast()) }
    }
    #[doc = "0xfc - "]
    #[inline(always)]
    pub const fn conf(self) -> CONF {
        unsafe { <CONF>::from_ptr(self.ptr.wrapping_add(252).cast()) }
    }
    #[doc = "0x100 - "]
    #[inline(always)]
    pub const fn status(self) -> STATUS {
        unsafe { <STATUS>::from_ptr(self.ptr.wrapping_add(256).cast()) }
    }
    #[doc = "0x104 - "]
    #[inline(always)]
    pub const fn cmd(self) -> CMD {
        unsafe { <CMD>::from_ptr(self.ptr.wrapping_add(260).cast()) }
    }
    #[doc = "0x108 - "]
    #[inline(always)]
    pub const fn int_raw(self) -> INT_RAW {
        unsafe { <INT_RAW>::from_ptr(self.ptr.wrapping_add(264).cast()) }
    }
    #[doc = "0x10c - "]
    #[inline(always)]
    pub const fn int_st(self) -> INT_ST {
        unsafe { <INT_ST>::from_ptr(self.ptr.wrapping_add(268).cast()) }
    }
    #[doc = "0x110 - "]
    #[inline(always)]
    pub const fn int_ena(self) -> INT_ENA {
        unsafe { <INT_ENA>::from_ptr(self.ptr.wrapping_add(272).cast()) }
    }
    #[doc = "0x114 - "]
    #[inline(always)]
    pub const fn int_clr(self) -> INT_CLR {
        unsafe { <INT_CLR>::from_ptr(self.ptr.wrapping_add(276).cast()) }
    }
    #[doc = "0x118 - "]
    #[inline(always)]
    pub const fn dac_conf(self) -> DAC_CONF {
        unsafe { <DAC_CONF>::from_ptr(self.ptr.wrapping_add(280).cast()) }
    }
    #[doc = "0x11c - "]
    #[inline(always)]
    pub const fn dec_status(self) -> DEC_STATUS {
        unsafe { <DEC_STATUS>::from_ptr(self.ptr.wrapping_add(284).cast()) }
    }
    #[doc = "0x1fc - "]
    #[inline(always)]
    pub const fn date(self) -> DATE {
        unsafe { <DATE>::from_ptr(self.ptr.wrapping_add(508).cast()) }
    }
}
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk0_rdata0::R)."]
pub type BLK0_RDATA0 = crate::Reg<blk0_rdata0::BLK0_RDATA0_SPEC>;
#[doc = ""]
pub mod blk0_rdata0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk0_rdata1::R)."]
pub type BLK0_RDATA1 = crate::Reg<blk0_rdata1::BLK0_RDATA1_SPEC>;
#[doc = ""]
pub mod blk0_rdata1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_rdata2::R), [`W`](blk0_rdata2::W)."]
pub type BLK0_RDATA2 = crate::Reg<blk0_rdata2::BLK0_RDATA2_SPEC>;
#[doc = ""]
pub mod blk0_rdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_rdata3::R), [`W`](blk0_rdata3::W)."]
pub type BLK0_RDATA3 = crate::Reg<blk0_rdata3::BLK0_RDATA3_SPEC>;
#[doc = ""]
pub mod blk0_rdata3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_rdata4::R), [`W`](blk0_rdata4::W)."]
pub type BLK0_RDATA4 = crate::Reg<blk0_rdata4::BLK0_RDATA4_SPEC>;
#[doc = ""]
pub mod blk0_rdata4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_rdata5::R), [`W`](blk0_rdata5::W)."]
pub type BLK0_RDATA5 = crate::Reg<blk0_rdata5::BLK0_RDATA5_SPEC>;
#[doc = ""]
pub mod blk0_rdata5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_rdata6::R), [`W`](blk0_rdata6::W)."]
pub type BLK0_RDATA6 = crate::Reg<blk0_rdata6::BLK0_RDATA6_SPEC>;
#[doc = ""]
pub mod blk0_rdata6;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata0::R), [`W`](blk0_wdata0::W)."]
pub type BLK0_WDATA0 = crate::Reg<blk0_wdata0::BLK0_WDATA0_SPEC>;
#[doc = ""]
pub mod blk0_wdata0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata1::R), [`W`](blk0_wdata1::W)."]
pub type BLK0_WDATA1 = crate::Reg<blk0_wdata1::BLK0_WDATA1_SPEC>;
#[doc = ""]
pub mod blk0_wdata1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata2::R), [`W`](blk0_wdata2::W)."]
pub type BLK0_WDATA2 = crate::Reg<blk0_wdata2::BLK0_WDATA2_SPEC>;
#[doc = ""]
pub mod blk0_wdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata3::R), [`W`](blk0_wdata3::W)."]
pub type BLK0_WDATA3 = crate::Reg<blk0_wdata3::BLK0_WDATA3_SPEC>;
#[doc = ""]
pub mod blk0_wdata3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata4::R), [`W`](blk0_wdata4::W)."]
pub type BLK0_WDATA4 = crate::Reg<blk0_wdata4::BLK0_WDATA4_SPEC>;
#[doc = ""]
pub mod blk0_wdata4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata5::R), [`W`](blk0_wdata5::W)."]
pub type BLK0_WDATA5 = crate::Reg<blk0_wdata5::BLK0_WDATA5_SPEC>;
#[doc = ""]
pub mod blk0_wdata5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk0_wdata6::R), [`W`](blk0_wdata6::W)."]
pub type BLK0_WDATA6 = crate::Reg<blk0_wdata6::BLK0_WDATA6_SPEC>;
#[doc = ""]
pub mod blk0_wdata6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata0::R)."]
pub type BLK1_RDATA0 = crate::Reg<blk1_rdata0::BLK1_RDATA0_SPEC>;
#[doc = ""]
pub mod blk1_rdata0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata1::R)."]
pub type BLK1_RDATA1 = crate::Reg<blk1_rdata1::BLK1_RDATA1_SPEC>;
#[doc = ""]
pub mod blk1_rdata1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata2::R)."]
pub type BLK1_RDATA2 = crate::Reg<blk1_rdata2::BLK1_RDATA2_SPEC>;
#[doc = ""]
pub mod blk1_rdata2;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata3::R)."]
pub type BLK1_RDATA3 = crate::Reg<blk1_rdata3::BLK1_RDATA3_SPEC>;
#[doc = ""]
pub mod blk1_rdata3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata4::R)."]
pub type BLK1_RDATA4 = crate::Reg<blk1_rdata4::BLK1_RDATA4_SPEC>;
#[doc = ""]
pub mod blk1_rdata4;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata5::R)."]
pub type BLK1_RDATA5 = crate::Reg<blk1_rdata5::BLK1_RDATA5_SPEC>;
#[doc = ""]
pub mod blk1_rdata5;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata6::R)."]
pub type BLK1_RDATA6 = crate::Reg<blk1_rdata6::BLK1_RDATA6_SPEC>;
#[doc = ""]
pub mod blk1_rdata6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk1_rdata7::R)."]
pub type BLK1_RDATA7 = crate::Reg<blk1_rdata7::BLK1_RDATA7_SPEC>;
#[doc = ""]
pub mod blk1_rdata7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata0::R)."]
pub type BLK2_RDATA0 = crate::Reg<blk2_rdata0::BLK2_RDATA0_SPEC>;
#[doc = ""]
pub mod blk2_rdata0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata1::R)."]
pub type BLK2_RDATA1 = crate::Reg<blk2_rdata1::BLK2_RDATA1_SPEC>;
#[doc = ""]
pub mod blk2_rdata1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata2::R)."]
pub type BLK2_RDATA2 = crate::Reg<blk2_rdata2::BLK2_RDATA2_SPEC>;
#[doc = ""]
pub mod blk2_rdata2;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata3::R)."]
pub type BLK2_RDATA3 = crate::Reg<blk2_rdata3::BLK2_RDATA3_SPEC>;
#[doc = ""]
pub mod blk2_rdata3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata4::R)."]
pub type BLK2_RDATA4 = crate::Reg<blk2_rdata4::BLK2_RDATA4_SPEC>;
#[doc = ""]
pub mod blk2_rdata4;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata5::R)."]
pub type BLK2_RDATA5 = crate::Reg<blk2_rdata5::BLK2_RDATA5_SPEC>;
#[doc = ""]
pub mod blk2_rdata5;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata6::R)."]
pub type BLK2_RDATA6 = crate::Reg<blk2_rdata6::BLK2_RDATA6_SPEC>;
#[doc = ""]
pub mod blk2_rdata6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk2_rdata7::R)."]
pub type BLK2_RDATA7 = crate::Reg<blk2_rdata7::BLK2_RDATA7_SPEC>;
#[doc = ""]
pub mod blk2_rdata7;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata0::R)."]
pub type BLK3_RDATA0 = crate::Reg<blk3_rdata0::BLK3_RDATA0_SPEC>;
#[doc = ""]
pub mod blk3_rdata0;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata1::R)."]
pub type BLK3_RDATA1 = crate::Reg<blk3_rdata1::BLK3_RDATA1_SPEC>;
#[doc = ""]
pub mod blk3_rdata1;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata2::R)."]
pub type BLK3_RDATA2 = crate::Reg<blk3_rdata2::BLK3_RDATA2_SPEC>;
#[doc = ""]
pub mod blk3_rdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_rdata3::R), [`W`](blk3_rdata3::W)."]
pub type BLK3_RDATA3 = crate::Reg<blk3_rdata3::BLK3_RDATA3_SPEC>;
#[doc = ""]
pub mod blk3_rdata3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata4::R)."]
pub type BLK3_RDATA4 = crate::Reg<blk3_rdata4::BLK3_RDATA4_SPEC>;
#[doc = ""]
pub mod blk3_rdata4;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata5::R)."]
pub type BLK3_RDATA5 = crate::Reg<blk3_rdata5::BLK3_RDATA5_SPEC>;
#[doc = ""]
pub mod blk3_rdata5;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata6::R)."]
pub type BLK3_RDATA6 = crate::Reg<blk3_rdata6::BLK3_RDATA6_SPEC>;
#[doc = ""]
pub mod blk3_rdata6;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_rdata7::R)."]
pub type BLK3_RDATA7 = crate::Reg<blk3_rdata7::BLK3_RDATA7_SPEC>;
#[doc = ""]
pub mod blk3_rdata7;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata0::R), [`W`](blk1_wdata0::W)."]
pub type BLK1_WDATA0 = crate::Reg<blk1_wdata0::BLK1_WDATA0_SPEC>;
#[doc = ""]
pub mod blk1_wdata0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata1::R), [`W`](blk1_wdata1::W)."]
pub type BLK1_WDATA1 = crate::Reg<blk1_wdata1::BLK1_WDATA1_SPEC>;
#[doc = ""]
pub mod blk1_wdata1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata2::R), [`W`](blk1_wdata2::W)."]
pub type BLK1_WDATA2 = crate::Reg<blk1_wdata2::BLK1_WDATA2_SPEC>;
#[doc = ""]
pub mod blk1_wdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata3::R), [`W`](blk1_wdata3::W)."]
pub type BLK1_WDATA3 = crate::Reg<blk1_wdata3::BLK1_WDATA3_SPEC>;
#[doc = ""]
pub mod blk1_wdata3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata4::R), [`W`](blk1_wdata4::W)."]
pub type BLK1_WDATA4 = crate::Reg<blk1_wdata4::BLK1_WDATA4_SPEC>;
#[doc = ""]
pub mod blk1_wdata4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata5::R), [`W`](blk1_wdata5::W)."]
pub type BLK1_WDATA5 = crate::Reg<blk1_wdata5::BLK1_WDATA5_SPEC>;
#[doc = ""]
pub mod blk1_wdata5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata6::R), [`W`](blk1_wdata6::W)."]
pub type BLK1_WDATA6 = crate::Reg<blk1_wdata6::BLK1_WDATA6_SPEC>;
#[doc = ""]
pub mod blk1_wdata6;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk1_wdata7::R), [`W`](blk1_wdata7::W)."]
pub type BLK1_WDATA7 = crate::Reg<blk1_wdata7::BLK1_WDATA7_SPEC>;
#[doc = ""]
pub mod blk1_wdata7;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata0::R), [`W`](blk2_wdata0::W)."]
pub type BLK2_WDATA0 = crate::Reg<blk2_wdata0::BLK2_WDATA0_SPEC>;
#[doc = ""]
pub mod blk2_wdata0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata1::R), [`W`](blk2_wdata1::W)."]
pub type BLK2_WDATA1 = crate::Reg<blk2_wdata1::BLK2_WDATA1_SPEC>;
#[doc = ""]
pub mod blk2_wdata1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata2::R), [`W`](blk2_wdata2::W)."]
pub type BLK2_WDATA2 = crate::Reg<blk2_wdata2::BLK2_WDATA2_SPEC>;
#[doc = ""]
pub mod blk2_wdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata3::R), [`W`](blk2_wdata3::W)."]
pub type BLK2_WDATA3 = crate::Reg<blk2_wdata3::BLK2_WDATA3_SPEC>;
#[doc = ""]
pub mod blk2_wdata3;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata4::R), [`W`](blk2_wdata4::W)."]
pub type BLK2_WDATA4 = crate::Reg<blk2_wdata4::BLK2_WDATA4_SPEC>;
#[doc = ""]
pub mod blk2_wdata4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata5::R), [`W`](blk2_wdata5::W)."]
pub type BLK2_WDATA5 = crate::Reg<blk2_wdata5::BLK2_WDATA5_SPEC>;
#[doc = ""]
pub mod blk2_wdata5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata6::R), [`W`](blk2_wdata6::W)."]
pub type BLK2_WDATA6 = crate::Reg<blk2_wdata6::BLK2_WDATA6_SPEC>;
#[doc = ""]
pub mod blk2_wdata6;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk2_wdata7::R), [`W`](blk2_wdata7::W)."]
pub type BLK2_WDATA7 = crate::Reg<blk2_wdata7::BLK2_WDATA7_SPEC>;
#[doc = ""]
pub mod blk2_wdata7;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata0::R), [`W`](blk3_wdata0::W)."]
pub type BLK3_WDATA0 = crate::Reg<blk3_wdata0::BLK3_WDATA0_SPEC>;
#[doc = ""]
pub mod blk3_wdata0;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata1::R), [`W`](blk3_wdata1::W)."]
pub type BLK3_WDATA1 = crate::Reg<blk3_wdata1::BLK3_WDATA1_SPEC>;
#[doc = ""]
pub mod blk3_wdata1;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata2::R), [`W`](blk3_wdata2::W)."]
pub type BLK3_WDATA2 = crate::Reg<blk3_wdata2::BLK3_WDATA2_SPEC>;
#[doc = ""]
pub mod blk3_wdata2;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata3::R), [`W`](blk3_wdata3::W)."]
pub type BLK3_WDATA3 = crate::Reg<blk3_wdata3::BLK3_WDATA3_SPEC>;
#[doc = ""]
pub mod blk3_wdata3;
#[doc = "Read-only, reset value `0`. Fields: [`R`](blk3_wdata4::R)."]
pub type BLK3_WDATA4 = crate::Reg<blk3_wdata4::BLK3_WDATA4_SPEC>;
#[doc = ""]
pub mod blk3_wdata4;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata5::R), [`W`](blk3_wdata5::W)."]
pub type BLK3_WDATA5 = crate::Reg<blk3_wdata5::BLK3_WDATA5_SPEC>;
#[doc = ""]
pub mod blk3_wdata5;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata6::R), [`W`](blk3_wdata6::W)."]
pub type BLK3_WDATA6 = crate::Reg<blk3_wdata6::BLK3_WDATA6_SPEC>;
#[doc = ""]
pub mod blk3_wdata6;
#[doc = "Read-write, reset value `0`. Fields: [`R`](blk3_wdata7::R), [`W`](blk3_wdata7::W)."]
pub type BLK3_WDATA7 = crate::Reg<blk3_wdata7::BLK3_WDATA7_SPEC>;
#[doc = ""]
pub mod blk3_wdata7;
#[doc = "Read-write, reset value `0x4052`. Fields: [`R`](clk::R), [`W`](clk::W)."]
pub type CLK = crate::Reg<clk::CLK_SPEC>;
#[doc = ""]
pub mod clk;
#[doc = "Read-write, reset value `0x0001_0000`. Fields: [`R`](conf::R), [`W`](conf::W)."]
pub type CONF = crate::Reg<conf::CONF_SPEC>;
#[doc = ""]
pub mod conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](status::R)."]
pub type STATUS = crate::Reg<status::STATUS_SPEC>;
#[doc = ""]
pub mod status;
#[doc = "Read-write, reset value `0`. Fields: [`R`](cmd::R), [`W`](cmd::W)."]
pub type CMD = crate::Reg<cmd::CMD_SPEC>;
#[doc = ""]
pub mod cmd;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_raw::R)."]
pub type INT_RAW = crate::Reg<int_raw::INT_RAW_SPEC>;
#[doc = ""]
pub mod int_raw;
#[doc = "Read-only, reset value `0`. Fields: [`R`](int_st::R)."]
pub type INT_ST = crate::Reg<int_st::INT_ST_SPEC>;
#[doc = ""]
pub mod int_st;
#[doc = "Read-write, reset value `0`. Fields: [`R`](int_ena::R), [`W`](int_ena::W)."]
pub type INT_ENA = crate::Reg<int_ena::INT_ENA_SPEC>;
#[doc = ""]
pub mod int_ena;
#[doc = "Write-only, reset value `0`. Fields: [`W`](int_clr::W)."]
pub type INT_CLR = crate::Reg<int_clr::INT_CLR_SPEC>;
#[doc = ""]
pub mod int_clr;
#[doc = "Read-write, reset value `0x28`. Fields: [`R`](dac_conf::R), [`W`](dac_conf::W)."]
pub type DAC_CONF = crate::Reg<dac_conf::DAC_CONF_SPEC>;
#[doc = ""]
pub mod dac_conf;
#[doc = "Read-only, reset value `0`. Fields: [`R`](dec_status::R)."]
pub type DEC_STATUS = crate::Reg<dec_status::DEC_STATUS_SPEC>;
#[doc = ""]
pub mod dec_status;
pub use crate::apb_ctrl::{date, DATE};
