#[doc = "Register `INT_IP%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u8,
}
#[doc = "Register `INT_IP%s` writer"]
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
    #[doc = "Bit 0 - Interrupt pending bit."]
    #[inline(always)]
    pub fn int_ip(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u8) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Interrupt pending bit."]
    #[inline(always)]
    pub fn int_ip(&mut self) -> crate::BitWriter<'_, INT_IP_SPEC> {
        <crate::BitWriter<'_, INT_IP_SPEC>>::new(self, 0)
    }
}
#[doc = "`INT_IP%s` register"]
pub struct INT_IP_SPEC;
unsafe impl crate::RegisterSpec for INT_IP_SPEC {
    type Ux = u8;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
