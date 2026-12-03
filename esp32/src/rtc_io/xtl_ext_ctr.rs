#[doc = "Register `XTL_EXT_CTR` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `XTL_EXT_CTR` writer"]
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
    #[doc = "Bits 27:31 - select the external xtl power source Ó0Ó select GPIO0 Ó1Ó select GPIO2 ...Ò17Ó select GPIO17"]
    #[inline(always)]
    pub fn sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 0x1f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 27:31 - select the external xtl power source Ó0Ó select GPIO0 Ó1Ó select GPIO2 ...Ò17Ó select GPIO17"]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::FieldWriter<'_, XTL_EXT_CTR_SPEC, 5> {
        <crate::FieldWriter<'_, XTL_EXT_CTR_SPEC, 5>>::new(self, 27)
    }
}
#[doc = "`XTL_EXT_CTR` register"]
pub struct XTL_EXT_CTR_SPEC;
unsafe impl crate::RegisterSpec for XTL_EXT_CTR_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
