#[doc = "Register `CHN_TMP_STATUS` reader"]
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
    #[doc = "Bits 0:14 - need_des"]
    #[inline(always)]
    pub fn pad_inactive_status(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x7fff) as u16)
    }
    #[doc = "Bits 15:29 - need_des"]
    #[inline(always)]
    pub fn pad_active_status(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 15) & 0x7fff) as u16)
    }
}
#[doc = "`CHN_TMP_STATUS` register"]
pub struct CHN_TMP_STATUS_SPEC;
unsafe impl crate::RegisterSpec for CHN_TMP_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
