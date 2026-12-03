#[doc = "Register `POWER_PD_HPPERI_RESERVE` writer"]
#[repr(transparent)]
pub struct W {
    bits: u32,
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - need_des"]
    #[inline(always)]
    pub fn hp_peri_reserve(
        &mut self,
    ) -> crate::FieldWriter<'_, POWER_PD_HPPERI_RESERVE_SPEC, 32, u32> {
        <crate::FieldWriter<'_, POWER_PD_HPPERI_RESERVE_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`POWER_PD_HPPERI_RESERVE` register"]
pub struct POWER_PD_HPPERI_RESERVE_SPEC;
unsafe impl crate::RegisterSpec for POWER_PD_HPPERI_RESERVE_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
