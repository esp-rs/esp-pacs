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
    #[doc = "0x00 - NA"]
    #[inline(always)]
    pub const fn id0(self) -> ID0 {
        unsafe { <ID0>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x08 - NA"]
    #[inline(always)]
    pub const fn compver0(self) -> COMPVER0 {
        unsafe { <COMPVER0>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x10 - NA"]
    #[inline(always)]
    pub const fn cfg0(self) -> CFG0 {
        unsafe { <CFG0>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x18 - NA"]
    #[inline(always)]
    pub const fn chen0(self) -> CHEN0 {
        unsafe { <CHEN0>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - NA"]
    #[inline(always)]
    pub const fn chen1(self) -> CHEN1 {
        unsafe { <CHEN1>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x30 - NA"]
    #[inline(always)]
    pub const fn intstatus0(self) -> INTSTATUS0 {
        unsafe { <INTSTATUS0>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x38 - NA"]
    #[inline(always)]
    pub const fn commonreg_intclear0(self) -> COMMONREG_INTCLEAR0 {
        unsafe { <COMMONREG_INTCLEAR0>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x40 - NA"]
    #[inline(always)]
    pub const fn commonreg_intstatus_enable0(self) -> COMMONREG_INTSTATUS_ENABLE0 {
        unsafe { <COMMONREG_INTSTATUS_ENABLE0>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x48 - NA"]
    #[inline(always)]
    pub const fn commonreg_intsignal_enable0(self) -> COMMONREG_INTSIGNAL_ENABLE0 {
        unsafe { <COMMONREG_INTSIGNAL_ENABLE0>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x50 - NA"]
    #[inline(always)]
    pub const fn commonreg_intstatus0(self) -> COMMONREG_INTSTATUS0 {
        unsafe { <COMMONREG_INTSTATUS0>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x58 - NA"]
    #[inline(always)]
    pub const fn reset0(self) -> RESET0 {
        unsafe { <RESET0>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
    #[doc = "0x60 - NA"]
    #[inline(always)]
    pub const fn lowpower_cfg0(self) -> LOWPOWER_CFG0 {
        unsafe { <LOWPOWER_CFG0>::from_ptr(self.ptr.wrapping_add(96).cast()) }
    }
    #[doc = "0x64 - NA"]
    #[inline(always)]
    pub const fn lowpower_cfg1(self) -> LOWPOWER_CFG1 {
        unsafe { <LOWPOWER_CFG1>::from_ptr(self.ptr.wrapping_add(100).cast()) }
    }
    #[doc = "0x100..0x500 - Cluster CH%s, containing CH?_SAR0, CH?_SAR1, CH?_DAR0, CH?_DAR1, CH?_BLOCK_TS0, CH?_CTL0, CH?_CTL1, CH?_CFG0, CH?_CFG1, CH?_LLP0, CH?_LLP1, CH?_STATUS0, CH?_STATUS1, CH?_SWHSSRC0, CH?_SWHSDST0, CH?_BLK_TFR_RESUMEREQ0, CH?_AXI_ID0, CH?_AXI_QOS0, CH?_SSTAT0, CH?_DSTAT0, CH?_SSTATAR0, CH?_SSTATAR1, CH?_DSTATAR0, CH?_DSTATAR1, CH?_INTSTATUS_ENABLE0, CH?_INTSTATUS_ENABLE1, CH?_INTSTATUS0, CH?_INTSTATUS1, CH?_INTSIGNAL_ENABLE0, CH?_INTSIGNAL_ENABLE1, CH?_INTCLEAR0, CH?_INTCLEAR1"]
    #[doc = ""]
    #[doc = "<div class=\"warning\">`n` is the index of cluster in the array. `n == 0` corresponds to `CH1` cluster.</div>"]
    #[inline(always)]
    pub const fn ch(self, n: usize) -> CH {
        #[allow(clippy::no_effect)]
        [(); 4][n];
        unsafe { <CH>::from_ptr(self.ptr.wrapping_add(256 + n * 256).cast()) }
    }
    #[doc = "Iterator for array of:"]
    #[doc = "0x100..0x500 - Cluster CH%s, containing CH?_SAR0, CH?_SAR1, CH?_DAR0, CH?_DAR1, CH?_BLOCK_TS0, CH?_CTL0, CH?_CTL1, CH?_CFG0, CH?_CFG1, CH?_LLP0, CH?_LLP1, CH?_STATUS0, CH?_STATUS1, CH?_SWHSSRC0, CH?_SWHSDST0, CH?_BLK_TFR_RESUMEREQ0, CH?_AXI_ID0, CH?_AXI_QOS0, CH?_SSTAT0, CH?_DSTAT0, CH?_SSTATAR0, CH?_SSTATAR1, CH?_DSTATAR0, CH?_DSTATAR1, CH?_INTSTATUS_ENABLE0, CH?_INTSTATUS_ENABLE1, CH?_INTSTATUS0, CH?_INTSTATUS1, CH?_INTSIGNAL_ENABLE0, CH?_INTSIGNAL_ENABLE1, CH?_INTCLEAR0, CH?_INTCLEAR1"]
    #[inline(always)]
    pub fn ch_iter(self) -> crate::ArrayIter<CH> {
        unsafe { crate::ArrayIter::new(self.ptr.wrapping_add(256), 256, 4) }
    }
}
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](id0::R)."]
pub type ID0 = crate::Reg<id0::ID0_SPEC>;
#[doc = "NA"]
pub mod id0;
#[doc = "NA\n\nRead-only, reset value `0x3230_302a`. Fields: [`R`](compver0::R)."]
pub type COMPVER0 = crate::Reg<compver0::COMPVER0_SPEC>;
#[doc = "NA"]
pub mod compver0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](cfg0::R), [`W`](cfg0::W)."]
pub type CFG0 = crate::Reg<cfg0::CFG0_SPEC>;
#[doc = "NA"]
pub mod cfg0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](chen0::R), [`W`](chen0::W)."]
pub type CHEN0 = crate::Reg<chen0::CHEN0_SPEC>;
#[doc = "NA"]
pub mod chen0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](chen1::R), [`W`](chen1::W)."]
pub type CHEN1 = crate::Reg<chen1::CHEN1_SPEC>;
#[doc = "NA"]
pub mod chen1;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](intstatus0::R)."]
pub type INTSTATUS0 = crate::Reg<intstatus0::INTSTATUS0_SPEC>;
#[doc = "NA"]
pub mod intstatus0;
#[doc = "NA\n\nWrite-only, reset value `0`. Fields: [`W`](commonreg_intclear0::W)."]
pub type COMMONREG_INTCLEAR0 = crate::Reg<commonreg_intclear0::COMMONREG_INTCLEAR0_SPEC>;
#[doc = "NA"]
pub mod commonreg_intclear0;
#[doc = "NA\n\nRead-write, reset value `0x001f_ff8f`. Fields: [`R`](commonreg_intstatus_enable0::R), [`W`](commonreg_intstatus_enable0::W)."]
pub type COMMONREG_INTSTATUS_ENABLE0 =
    crate::Reg<commonreg_intstatus_enable0::COMMONREG_INTSTATUS_ENABLE0_SPEC>;
#[doc = "NA"]
pub mod commonreg_intstatus_enable0;
#[doc = "NA\n\nRead-write, reset value `0x001f_ff8f`. Fields: [`R`](commonreg_intsignal_enable0::R), [`W`](commonreg_intsignal_enable0::W)."]
pub type COMMONREG_INTSIGNAL_ENABLE0 =
    crate::Reg<commonreg_intsignal_enable0::COMMONREG_INTSIGNAL_ENABLE0_SPEC>;
#[doc = "NA"]
pub mod commonreg_intsignal_enable0;
#[doc = "NA\n\nRead-only, reset value `0`. Fields: [`R`](commonreg_intstatus0::R)."]
pub type COMMONREG_INTSTATUS0 = crate::Reg<commonreg_intstatus0::COMMONREG_INTSTATUS0_SPEC>;
#[doc = "NA"]
pub mod commonreg_intstatus0;
#[doc = "NA\n\nRead-write, reset value `0`. Fields: [`R`](reset0::R), [`W`](reset0::W)."]
pub type RESET0 = crate::Reg<reset0::RESET0_SPEC>;
#[doc = "NA"]
pub mod reset0;
#[doc = "NA\n\nRead-write, reset value `0x0f`. Fields: [`R`](lowpower_cfg0::R), [`W`](lowpower_cfg0::W)."]
pub type LOWPOWER_CFG0 = crate::Reg<lowpower_cfg0::LOWPOWER_CFG0_SPEC>;
#[doc = "NA"]
pub mod lowpower_cfg0;
#[doc = "NA\n\nRead-write, reset value `0x0040_4040`. Fields: [`R`](lowpower_cfg1::R), [`W`](lowpower_cfg1::W)."]
pub type LOWPOWER_CFG1 = crate::Reg<lowpower_cfg1::LOWPOWER_CFG1_SPEC>;
#[doc = "NA"]
pub mod lowpower_cfg1;
#[doc = "Cluster CH%s, containing CH?_SAR0, CH?_SAR1, CH?_DAR0, CH?_DAR1, CH?_BLOCK_TS0, CH?_CTL0, CH?_CTL1, CH?_CFG0, CH?_CFG1, CH?_LLP0, CH?_LLP1, CH?_STATUS0, CH?_STATUS1, CH?_SWHSSRC0, CH?_SWHSDST0, CH?_BLK_TFR_RESUMEREQ0, CH?_AXI_ID0, CH?_AXI_QOS0, CH?_SSTAT0, CH?_DSTAT0, CH?_SSTATAR0, CH?_SSTATAR1, CH?_DSTATAR0, CH?_DSTATAR1, CH?_INTSTATUS_ENABLE0, CH?_INTSTATUS_ENABLE1, CH?_INTSTATUS0, CH?_INTSTATUS1, CH?_INTSIGNAL_ENABLE0, CH?_INTSIGNAL_ENABLE1, CH?_INTCLEAR0, CH?_INTCLEAR1"]
pub use self::ch::CH;
#[doc = r"Cluster"]
#[doc = "Cluster CH%s, containing CH?_SAR0, CH?_SAR1, CH?_DAR0, CH?_DAR1, CH?_BLOCK_TS0, CH?_CTL0, CH?_CTL1, CH?_CFG0, CH?_CFG1, CH?_LLP0, CH?_LLP1, CH?_STATUS0, CH?_STATUS1, CH?_SWHSSRC0, CH?_SWHSDST0, CH?_BLK_TFR_RESUMEREQ0, CH?_AXI_ID0, CH?_AXI_QOS0, CH?_SSTAT0, CH?_DSTAT0, CH?_SSTATAR0, CH?_SSTATAR1, CH?_DSTATAR0, CH?_DSTATAR1, CH?_INTSTATUS_ENABLE0, CH?_INTSTATUS_ENABLE1, CH?_INTSTATUS0, CH?_INTSTATUS1, CH?_INTSIGNAL_ENABLE0, CH?_INTSIGNAL_ENABLE1, CH?_INTCLEAR0, CH?_INTCLEAR1"]
pub mod ch;
