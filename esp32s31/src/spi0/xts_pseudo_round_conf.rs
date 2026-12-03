#[doc = "Register `XTS_PSEUDO_ROUND_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTS_PSEUDO_ROUND_CONF` writer"]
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
    #[doc = "Bits 0:1 - Set the mode of pseudo. 2'b00: crypto without pseudo. 2'b01: state T with pseudo and state D without pseudo. 2'b10: state T with pseudo and state D with few pseudo. 2'b11: crypto with pseudo."]
    #[inline(always)]
    pub fn mode_pseudo(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bits 2:4 - xts aes peseudo function base round that must be peformed."]
    #[inline(always)]
    pub fn pseudo_rng_cnt(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bits 5:8 - xts aes peseudo function base round that must be peformed."]
    #[inline(always)]
    pub fn pseudo_base(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x0f) as u8)
    }
    #[doc = "Bits 9:10 - xts aes peseudo function increment round that will be peformed randomly between 0 & 2**(inc+1)."]
    #[inline(always)]
    pub fn pseudo_inc(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 9) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Set the mode of pseudo. 2'b00: crypto without pseudo. 2'b01: state T with pseudo and state D without pseudo. 2'b10: state T with pseudo and state D with few pseudo. 2'b11: crypto with pseudo."]
    #[inline(always)]
    pub fn mode_pseudo(&mut self) -> crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bits 2:4 - xts aes peseudo function base round that must be peformed."]
    #[inline(always)]
    pub fn pseudo_rng_cnt(&mut self) -> crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 3> {
        <crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bits 5:8 - xts aes peseudo function base round that must be peformed."]
    #[inline(always)]
    pub fn pseudo_base(&mut self) -> crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 4>>::new(self, 5)
    }
    #[doc = "Bits 9:10 - xts aes peseudo function increment round that will be peformed randomly between 0 & 2**(inc+1)."]
    #[inline(always)]
    pub fn pseudo_inc(&mut self) -> crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, XTS_PSEUDO_ROUND_CONF_SPEC, 2>>::new(self, 9)
    }
}
#[doc = "`XTS_PSEUDO_ROUND_CONF` register"]
pub struct XTS_PSEUDO_ROUND_CONF_SPEC;
unsafe impl crate::RegisterSpec for XTS_PSEUDO_ROUND_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x045c;
}
