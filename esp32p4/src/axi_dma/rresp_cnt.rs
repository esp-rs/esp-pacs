#[doc = "Register `RRESP_CNT` reader"]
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
    #[doc = "Bits 0:3 - axi rd responce cnt reg."]
    #[inline(always)]
    pub fn rresp_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "`RRESP_CNT` register"]
pub struct RRESP_CNT_SPEC;
unsafe impl crate::RegisterSpec for RRESP_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
