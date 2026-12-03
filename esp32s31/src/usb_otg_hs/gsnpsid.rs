#[doc = "Register `GSNPSID` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:31 - Release number of the controller being used currently. Bits \\[31:16\\]: - 0x4f54: ASCII Value for OT Bits \\[15:0\\]: Current Release Number. For example, 0x400a corresponds to v4.00a Release number."]
    #[inline(always)]
    pub fn synopsysid(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`GSNPSID` register"]
pub struct GSNPSID_SPEC;
unsafe impl crate::RegisterSpec for GSNPSID_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
    const RESET_VALUE: u32 = 0x4f54_430a;
}
