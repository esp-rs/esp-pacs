#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_6` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_6` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bits 0:2 - BackUp access rtcfast_l permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_l(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 7) as u8)
    }
    #[doc = "Bits 3:5 - BackUp access rtcfast_h permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_h(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:2 - BackUp access rtcfast_l permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_l(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_6_SPEC, 3> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_6_SPEC, 3>>::new(self, 0)
    }
    #[doc = "Bits 3:5 - BackUp access rtcfast_h permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_h(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_6_SPEC, 3> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_6_SPEC, 3>>::new(self, 3)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_6` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_6_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_6_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3f;
}
