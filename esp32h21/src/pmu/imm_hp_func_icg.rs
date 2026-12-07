#[doc = "Register `IMM_HP_FUNC_ICG` writer"]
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
    #[doc = "Bit 31 - need_des"]
    #[inline(always)]
    pub fn update_dig_icg_func_en(&mut self) -> crate::BitWriter<'_, IMM_HP_FUNC_ICG_SPEC> {
        <crate::BitWriter<'_, IMM_HP_FUNC_ICG_SPEC>>::new(self, 31)
    }
}
#[doc = "`IMM_HP_FUNC_ICG` register"]
pub struct IMM_HP_FUNC_ICG_SPEC;
unsafe impl crate::RegisterSpec for IMM_HP_FUNC_ICG_SPEC {
    type Ux = u32;
    type Access = crate::WriteOnly;
    type R = ();
    type W = W;
}
