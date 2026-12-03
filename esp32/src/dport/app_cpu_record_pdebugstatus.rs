#[doc = "Register `APP_CPU_RECORD_PDEBUGSTATUS` reader"]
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
    #[doc = "Bits 0:7"]
    #[inline(always)]
    pub fn record_app_pdebugstatus(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
#[doc = "`APP_CPU_RECORD_PDEBUGSTATUS` register"]
pub struct APP_CPU_RECORD_PDEBUGSTATUS_SPEC;
unsafe impl crate::RegisterSpec for APP_CPU_RECORD_PDEBUGSTATUS_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
