#[doc = "Register `U0_CONF3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `U0_CONF3` writer"]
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
    #[doc = "Bits 0:15 - Configures the forward rotation step value for unit 0."]
    #[inline(always)]
    pub fn cnt_h_step_u0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0xffff) as u16)
    }
    #[doc = "Bits 16:31 - Configures the reverse rotation step value for unit 0."]
    #[inline(always)]
    pub fn cnt_l_step_u0(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new(((self.bits >> 16) & 0xffff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:15 - Configures the forward rotation step value for unit 0."]
    #[inline(always)]
    pub fn cnt_h_step_u0(&mut self) -> crate::FieldWriter<'_, U0_CONF3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, U0_CONF3_SPEC, 16, u16>>::new(self, 0)
    }
    #[doc = "Bits 16:31 - Configures the reverse rotation step value for unit 0."]
    #[inline(always)]
    pub fn cnt_l_step_u0(&mut self) -> crate::FieldWriter<'_, U0_CONF3_SPEC, 16, u16> {
        <crate::FieldWriter<'_, U0_CONF3_SPEC, 16, u16>>::new(self, 16)
    }
}
#[doc = "`U0_CONF3` register"]
pub struct U0_CONF3_SPEC;
unsafe impl crate::RegisterSpec for U0_CONF3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
