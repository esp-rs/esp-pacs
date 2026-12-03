#[doc = "Register `LP_SLEEP_LP_REGULATOR1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `LP_SLEEP_LP_REGULATOR1` writer"]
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
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn lp_sleep_lp_regulator_drv_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 28) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 28:31 - need_des"]
    #[inline(always)]
    pub fn lp_sleep_lp_regulator_drv_b(
        &mut self,
    ) -> crate::FieldWriter<'_, LP_SLEEP_LP_REGULATOR1_SPEC, 4> {
        <crate::FieldWriter<'_, LP_SLEEP_LP_REGULATOR1_SPEC, 4>>::new(self, 28)
    }
}
#[doc = "`LP_SLEEP_LP_REGULATOR1` register"]
pub struct LP_SLEEP_LP_REGULATOR1_SPEC;
unsafe impl crate::RegisterSpec for LP_SLEEP_LP_REGULATOR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
