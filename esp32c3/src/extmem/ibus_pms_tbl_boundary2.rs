#[doc = "Register `IBUS_PMS_TBL_BOUNDARY2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `IBUS_PMS_TBL_BOUNDARY2` writer"]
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
    #[doc = "Bits 0:11 - The bit is used to configure the ibus permission control section boundary2"]
    #[inline(always)]
    pub fn ibus_pms_boundary2(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x0fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:11 - The bit is used to configure the ibus permission control section boundary2"]
    #[inline(always)]
    pub fn ibus_pms_boundary2(
        &mut self,
    ) -> crate::FieldWriter<'_, IBUS_PMS_TBL_BOUNDARY2_SPEC, 12, u16> {
        <crate::FieldWriter<'_, IBUS_PMS_TBL_BOUNDARY2_SPEC, 12, u16>>::new(self, 0)
    }
}
#[doc = "`IBUS_PMS_TBL_BOUNDARY2` register"]
pub struct IBUS_PMS_TBL_BOUNDARY2_SPEC;
unsafe impl crate::RegisterSpec for IBUS_PMS_TBL_BOUNDARY2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0800;
}
