#[doc = "Register `HP2LP_INTR_GROUP3_EN` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `HP2LP_INTR_GROUP3_EN` writer"]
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
    #[doc = "Bits 0:13 - Set each bit to enable corresponding peripheral interrupt to LP CPU."]
    #[inline(always)]
    pub fn h2lp_intr_group3_en(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x3fff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:13 - Set each bit to enable corresponding peripheral interrupt to LP CPU."]
    #[inline(always)]
    pub fn h2lp_intr_group3_en(
        &mut self,
    ) -> crate::FieldWriter<'_, HP2LP_INTR_GROUP3_EN_SPEC, 14, u16> {
        <crate::FieldWriter<'_, HP2LP_INTR_GROUP3_EN_SPEC, 14, u16>>::new(self, 0)
    }
}
#[doc = "`HP2LP_INTR_GROUP3_EN` register"]
pub struct HP2LP_INTR_GROUP3_EN_SPEC;
unsafe impl crate::RegisterSpec for HP2LP_INTR_GROUP3_EN_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x3fff;
}
