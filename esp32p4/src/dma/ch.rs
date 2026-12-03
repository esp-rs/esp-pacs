#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Cluster CH%s, containing CH?_SAR0, CH?_SAR1, CH?_DAR0, CH?_DAR1, CH?_BLOCK_TS0, CH?_CTL0, CH?_CTL1, CH?_CFG0, CH?_CFG1, CH?_LLP0, CH?_LLP1, CH?_STATUS0, CH?_STATUS1, CH?_SWHSSRC0, CH?_SWHSDST0, CH?_BLK_TFR_RESUMEREQ0, CH?_AXI_ID0, CH?_AXI_QOS0, CH?_SSTAT0, CH?_DSTAT0, CH?_SSTATAR0, CH?_SSTATAR1, CH?_DSTATAR0, CH?_DSTATAR1, CH?_INTSTATUS_ENABLE0, CH?_INTSTATUS_ENABLE1, CH?_INTSTATUS0, CH?_INTSTATUS1, CH?_INTSIGNAL_ENABLE0, CH?_INTSIGNAL_ENABLE1, CH?_INTCLEAR0, CH?_INTCLEAR1"]
pub struct CH {
    ptr: *mut u8,
}
unsafe impl Send for CH {}
unsafe impl crate::FromPtr for CH {
    #[inline(always)]
    unsafe fn from_ptr(ptr: *mut u8) -> Self {
        Self { ptr }
    }
}
impl CH {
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
    #[doc = "0x00 - NA"]
    #[inline(always)]
    pub const fn sar0(self) -> SAR0 {
        unsafe { <SAR0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - NA"]
    #[inline(always)]
    pub const fn sar1(self) -> SAR1 {
        unsafe { <SAR1>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn dar0(self) -> DAR0 {
        unsafe { <DAR0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - NA"]
    #[inline(always)]
    pub const fn dar1(self) -> DAR1 {
        unsafe { <DAR1>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - NA"]
    #[inline(always)]
    pub const fn block_ts0(self) -> BLOCK_TS0 {
        unsafe { <BLOCK_TS0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x18 - NA"]
    #[inline(always)]
    pub const fn ctl0(self) -> CTL0 {
        unsafe { <CTL0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - NA"]
    #[inline(always)]
    pub const fn ctl1(self) -> CTL1 {
        unsafe { <CTL1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x20 - NA"]
    #[inline(always)]
    pub const fn cfg0(self) -> CFG0 {
        unsafe { <CFG0>::from_ptr(self.ptr.wrapping_add(32).cast()) }
    }
    #[doc = "0x24 - NA"]
    #[inline(always)]
    pub const fn cfg1(self) -> CFG1 {
        unsafe { <CFG1>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - NA"]
    #[inline(always)]
    pub const fn llp0(self) -> LLP0 {
        unsafe { <LLP0>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x2c - NA"]
    #[inline(always)]
    pub const fn llp1(self) -> LLP1 {
        unsafe { <LLP1>::from_ptr(self.ptr.wrapping_add(44).cast()) }
    }
    #[doc = "0x30 - NA"]
    #[inline(always)]
    pub const fn status0(self) -> STATUS0 {
        unsafe { <STATUS0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x34 - NA"]
    #[inline(always)]
    pub const fn status1(self) -> STATUS1 {
        unsafe { <STATUS1>::from_ptr(self.ptr.wrapping_add(52).cast()) }
    }
    #[doc = "0x38 - NA"]
    #[inline(always)]
    pub const fn swhssrc0(self) -> SWHSSRC0 {
        unsafe { <SWHSSRC0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn swhsdst0(self) -> SWHSDST0 {
        unsafe { <SWHSDST0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - NA"]
    #[inline(always)]
    pub const fn blk_tfr_resumereq0(self) -> BLK_TFR_RESUMEREQ0 {
        unsafe { <BLK_TFR_RESUMEREQ0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn axi_id0(self) -> AXI_ID0 {
        unsafe { <AXI_ID0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x58 - NA"]
    #[inline(always)]
    pub const fn axi_qos0(self) -> AXI_QOS0 {
        unsafe { <AXI_QOS0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn sstat0(self) -> SSTAT0 {
        unsafe { <SSTAT0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x68 - NA"]
    #[inline(always)]
    pub const fn dstat0(self) -> DSTAT0 {
        unsafe { <DSTAT0>::from_ptr(self.ptr.wrapping_add(104).cast()) }
    }
    #[doc = "0x70 - NA"]
    #[inline(always)]
    pub const fn sstatar0(self) -> SSTATAR0 {
        unsafe { <SSTATAR0>::from_ptr(self.ptr.wrapping_add(112).cast()) }
    }
    #[doc = "0x74 - NA"]
    #[inline(always)]
    pub const fn sstatar1(self) -> SSTATAR1 {
        unsafe { <SSTATAR1>::from_ptr(self.ptr.wrapping_add(116).cast()) }
    }
    #[doc = "0x78 - NA"]
    #[inline(always)]
    pub const fn dstatar0(self) -> DSTATAR0 {
        unsafe { <DSTATAR0>::from_ptr(self.ptr.wrapping_add(120).cast()) }
    }
    #[doc = "0x7c - NA"]
    #[inline(always)]
    pub const fn dstatar1(self) -> DSTATAR1 {
        unsafe { <DSTATAR1>::from_ptr(self.ptr.wrapping_add(124).cast()) }
    }
    #[doc = "0x80 - NA"]
    #[inline(always)]
    pub const fn intstatus_enable0(self) -> INTSTATUS_ENABLE0 {
        unsafe { <INTSTATUS_ENABLE0>::from_ptr(self.ptr.wrapping_add(128).cast()) }
    }
    #[doc = "0x84 - NA"]
    #[inline(always)]
    pub const fn intstatus_enable1(self) -> INTSTATUS_ENABLE1 {
        unsafe { <INTSTATUS_ENABLE1>::from_ptr(self.ptr.wrapping_add(132).cast()) }
    }
    #[doc = "0x88 - NA"]
    #[inline(always)]
    pub const fn intstatus0(self) -> INTSTATUS0 {
        unsafe { <INTSTATUS0>::from_ptr(self.ptr.wrapping_add(136).cast()) }
    }
    #[doc = "0x8c - NA"]
    #[inline(always)]
    pub const fn intstatus1(self) -> INTSTATUS1 {
        unsafe { <INTSTATUS1>::from_ptr(self.ptr.wrapping_add(140).cast()) }
    }
    #[doc = "0x90 - NA"]
    #[inline(always)]
    pub const fn intsignal_enable0(self) -> INTSIGNAL_ENABLE0 {
        unsafe { <INTSIGNAL_ENABLE0>::from_ptr(self.ptr.wrapping_add(144).cast()) }
    }
    #[doc = "0x94 - NA"]
    #[inline(always)]
    pub const fn intsignal_enable1(self) -> INTSIGNAL_ENABLE1 {
        unsafe { <INTSIGNAL_ENABLE1>::from_ptr(self.ptr.wrapping_add(148).cast()) }
    }
    #[doc = "0x98 - NA"]
    #[inline(always)]
    pub const fn intclear0(self) -> INTCLEAR0 {
        unsafe { <INTCLEAR0>::from_ptr(self.ptr.wrapping_add(152).cast()) }
    }
    #[doc = "0x9c - NA"]
    #[inline(always)]
    pub const fn intclear1(self) -> INTCLEAR1 {
        unsafe { <INTCLEAR1>::from_ptr(self.ptr.wrapping_add(156).cast()) }
    }
}
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sar0::R), [`W`](sar0::W)."]
pub type SAR0 = crate::Reg<sar0::SAR0_SPEC>;
#[doc = "NA"]
pub mod sar0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sar1::R), [`W`](sar1::W)."]
pub type SAR1 = crate::Reg<sar1::SAR1_SPEC>;
#[doc = "NA"]
pub mod sar1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dar0::R), [`W`](dar0::W)."]
pub type DAR0 = crate::Reg<dar0::DAR0_SPEC>;
#[doc = "NA"]
pub mod dar0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dar1::R), [`W`](dar1::W)."]
pub type DAR1 = crate::Reg<dar1::DAR1_SPEC>;
#[doc = "NA"]
pub mod dar1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](block_ts0::R), [`W`](block_ts0::W)."]
pub type BLOCK_TS0 = crate::Reg<block_ts0::BLOCK_TS0_SPEC>;
#[doc = "NA"]
pub mod block_ts0;
#[doc = "NA\n\nRead-write, reset value `0x1200`. Fields: [`R`](ctl0::R), [`W`](ctl0::W)."]
pub type CTL0 = crate::Reg<ctl0::CTL0_SPEC>;
#[doc = "NA"]
pub mod ctl0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](ctl1::R), [`W`](ctl1::W)."]
pub type CTL1 = crate::Reg<ctl1::CTL1_SPEC>;
#[doc = "NA"]
pub mod ctl1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cfg0::R), [`W`](cfg0::W)."]
pub type CFG0 = crate::Reg<cfg0::CFG0_SPEC>;
#[doc = "NA"]
pub mod cfg0;
#[doc = "NA\n\nRead-write, reset value `0x0006_001b`. Fields: [`R`](cfg1::R), [`W`](cfg1::W)."]
pub type CFG1 = crate::Reg<cfg1::CFG1_SPEC>;
#[doc = "NA"]
pub mod cfg1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](llp0::R), [`W`](llp0::W)."]
pub type LLP0 = crate::Reg<llp0::LLP0_SPEC>;
#[doc = "NA"]
pub mod llp0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](llp1::R), [`W`](llp1::W)."]
pub type LLP1 = crate::Reg<llp1::LLP1_SPEC>;
#[doc = "NA"]
pub mod llp1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](status0::R)."]
pub type STATUS0 = crate::Reg<status0::STATUS0_SPEC>;
#[doc = "NA"]
pub mod status0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](status1::R)."]
pub type STATUS1 = crate::Reg<status1::STATUS1_SPEC>;
#[doc = "NA"]
pub mod status1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](swhssrc0::R), [`W`](swhssrc0::W)."]
pub type SWHSSRC0 = crate::Reg<swhssrc0::SWHSSRC0_SPEC>;
#[doc = "NA"]
pub mod swhssrc0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](swhsdst0::R), [`W`](swhsdst0::W)."]
pub type SWHSDST0 = crate::Reg<swhsdst0::SWHSDST0_SPEC>;
#[doc = "NA"]
pub mod swhsdst0;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](blk_tfr_resumereq0::W)."]
pub type BLK_TFR_RESUMEREQ0 = crate::Reg<blk_tfr_resumereq0::BLK_TFR_RESUMEREQ0_SPEC>;
#[doc = "NA"]
pub mod blk_tfr_resumereq0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](axi_id0::R), [`W`](axi_id0::W)."]
pub type AXI_ID0 = crate::Reg<axi_id0::AXI_ID0_SPEC>;
#[doc = "NA"]
pub mod axi_id0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](axi_qos0::R), [`W`](axi_qos0::W)."]
pub type AXI_QOS0 = crate::Reg<axi_qos0::AXI_QOS0_SPEC>;
#[doc = "NA"]
pub mod axi_qos0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](sstat0::R)."]
pub type SSTAT0 = crate::Reg<sstat0::SSTAT0_SPEC>;
#[doc = "NA"]
pub mod sstat0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](dstat0::R)."]
pub type DSTAT0 = crate::Reg<dstat0::DSTAT0_SPEC>;
#[doc = "NA"]
pub mod dstat0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sstatar0::R), [`W`](sstatar0::W)."]
pub type SSTATAR0 = crate::Reg<sstatar0::SSTATAR0_SPEC>;
#[doc = "NA"]
pub mod sstatar0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](sstatar1::R), [`W`](sstatar1::W)."]
pub type SSTATAR1 = crate::Reg<sstatar1::SSTATAR1_SPEC>;
#[doc = "NA"]
pub mod sstatar1;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dstatar0::R), [`W`](dstatar0::W)."]
pub type DSTATAR0 = crate::Reg<dstatar0::DSTATAR0_SPEC>;
#[doc = "NA"]
pub mod dstatar0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](dstatar1::R), [`W`](dstatar1::W)."]
pub type DSTATAR1 = crate::Reg<dstatar1::DSTATAR1_SPEC>;
#[doc = "NA"]
pub mod dstatar1;
#[doc = "NA\n\nRead-write, reset value `0xfa3f_7ffb`. Fields: [`R`](intstatus_enable0::R), [`W`](intstatus_enable0::W)."]
pub type INTSTATUS_ENABLE0 = crate::Reg<intstatus_enable0::INTSTATUS_ENABLE0_SPEC>;
#[doc = "NA"]
pub mod intstatus_enable0;
#[doc = "NA\n\nRead-only, reset value `0x0f`. Fields: [`R`](intstatus_enable1::R)."]
pub type INTSTATUS_ENABLE1 = crate::Reg<intstatus_enable1::INTSTATUS_ENABLE1_SPEC>;
#[doc = "NA"]
pub mod intstatus_enable1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intstatus0::R)."]
pub type INTSTATUS0 = crate::Reg<intstatus0::INTSTATUS0_SPEC>;
#[doc = "NA"]
pub mod intstatus0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intstatus1::R)."]
pub type INTSTATUS1 = crate::Reg<intstatus1::INTSTATUS1_SPEC>;
#[doc = "NA"]
pub mod intstatus1;
#[doc = "NA\n\nRead-write, reset value `0xfa3f_7ffb`. Fields: [`R`](intsignal_enable0::R), [`W`](intsignal_enable0::W)."]
pub type INTSIGNAL_ENABLE0 = crate::Reg<intsignal_enable0::INTSIGNAL_ENABLE0_SPEC>;
#[doc = "NA"]
pub mod intsignal_enable0;
#[doc = "NA\n\nRead-only, reset value `0x0f`. Fields: [`R`](intsignal_enable1::R)."]
pub type INTSIGNAL_ENABLE1 = crate::Reg<intsignal_enable1::INTSIGNAL_ENABLE1_SPEC>;
#[doc = "NA"]
pub mod intsignal_enable1;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](intclear0::W)."]
pub type INTCLEAR0 = crate::Reg<intclear0::INTCLEAR0_SPEC>;
#[doc = "NA"]
pub mod intclear0;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](intclear1::W)."]
pub type INTCLEAR1 = crate::Reg<intclear1::INTCLEAR1_SPEC>;
#[doc = "NA"]
pub mod intclear1;
