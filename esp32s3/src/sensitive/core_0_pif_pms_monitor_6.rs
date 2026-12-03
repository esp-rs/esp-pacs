#[doc = "Register `CORE_0_PIF_PMS_MONITOR_6` reader"]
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
    #[doc = "Bits 0:31 - Record address information when core0 initiate unsupported access type."]
    #[inline(always)]
    pub fn core_0_pif_pms_monitor_nonword_violate_status_haddr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
#[doc = "`CORE_0_PIF_PMS_MONITOR_6` register"]
pub struct CORE_0_PIF_PMS_MONITOR_6_SPEC;
unsafe impl crate::RegisterSpec for CORE_0_PIF_PMS_MONITOR_6_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
