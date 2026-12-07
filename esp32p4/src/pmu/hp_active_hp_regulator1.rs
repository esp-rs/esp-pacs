#[doc = "Register `HP_ACTIVE_HP_REGULATOR1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_HP_REGULATOR1` writer"]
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
    #[doc = "Bits 26:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_drv_b(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 26) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 26:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_hp_regulator_drv_b(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR1_SPEC, 6> {
        <crate::FieldWriter<'_, HP_ACTIVE_HP_REGULATOR1_SPEC, 6>>::new(self, 26)
    }
}
#[doc = "`HP_ACTIVE_HP_REGULATOR1` register"]
pub struct HP_ACTIVE_HP_REGULATOR1_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_HP_REGULATOR1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
