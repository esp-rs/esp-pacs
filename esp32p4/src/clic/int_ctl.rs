#[doc = "Register `INT_CTL%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `INT_CTL%s` writer"]
#[repr(transparent)]
pub struct W {
    bits: u8,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u8 {
        self.bits
    }
    #[doc = "Bits 5:7 - Configures the level and priority of the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn ctl(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits >> 5) & 7)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 5:7 - Configures the level and priority of the ith CLIC machine mode interrupt."]
    #[inline(always)]
    pub fn ctl(&mut self) -> crate::FieldWriter<'_, INT_CTL_SPEC, 3> {
        <crate::FieldWriter<'_, INT_CTL_SPEC, 3>>::new(self, 5)
    }
}
#[doc = "`INT_CTL%s` register"]
pub struct INT_CTL_SPEC;
unsafe impl crate::RegisterSpec for INT_CTL_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
