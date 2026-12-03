#[doc = "Register `APP_INTRUSION_STATUS` reader"]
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
    #[doc = "Bits 0:3"]
    #[inline(always)]
    pub fn app_intrusion_record(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
}
#[doc = "`APP_INTRUSION_STATUS` register"]
pub struct APP_INTRUSION_STATUS_SPEC;
unsafe impl crate::RegisterSpec for APP_INTRUSION_STATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
