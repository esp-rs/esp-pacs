#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_5` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BACKUP_BUS_PMS_CONSTRAIN_5` writer"]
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
    #[doc = "Bits 0:10 - BackUp access rtcfast_spltaddr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_spltaddr(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - BackUp access rtcfast_spltaddr permission."]
    #[inline(always)]
    pub fn backup_bus_pms_constrain_rtcfast_spltaddr(
        &mut self,
    ) -> crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_5_SPEC, 11, u16> {
        <crate::FieldWriter<'_, BACKUP_BUS_PMS_CONSTRAIN_5_SPEC, 11, u16>>::new(self, 0)
    }
}
#[doc = "`BACKUP_BUS_PMS_CONSTRAIN_5` register"]
pub struct BACKUP_BUS_PMS_CONSTRAIN_5_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_CONSTRAIN_5_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x07ff;
}
