#[doc = "Register `RD_WR_DIS` reader"]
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
    #[doc = "Bits 0:7 - Disable programming of individual eFuses."]
    #[inline(always)]
    pub fn wr_dis(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`RD_WR_DIS` register"]
pub struct RD_WR_DIS_SPEC;
unsafe impl crate::RegisterSpec for RD_WR_DIS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
