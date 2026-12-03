#[doc = "Register `HP_ACTIVE_ICG_MODEM` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP_ACTIVE_ICG_MODEM` writer"]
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
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_icg_modem_code(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 30:31 - need_des"]
    #[inline(always)]
    pub fn hp_active_dig_icg_modem_code(
        &mut self,
    ) -> crate::FieldWriter<'_, HP_ACTIVE_ICG_MODEM_SPEC, 2> {
        <crate::FieldWriter<'_, HP_ACTIVE_ICG_MODEM_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`HP_ACTIVE_ICG_MODEM` register"]
pub struct HP_ACTIVE_ICG_MODEM_SPEC;
unsafe impl crate::RegisterSpec for HP_ACTIVE_ICG_MODEM_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
