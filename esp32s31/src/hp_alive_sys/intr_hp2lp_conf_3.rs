#[doc = "Register `INTR_HP2LP_CONF_3` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `INTR_HP2LP_CONF_3` writer"]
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
    #[doc = "Bits 0:31 - reserved"]
    #[inline(always)]
    pub fn intr_hp2lp_en_3(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:31 - reserved"]
    #[inline(always)]
    pub fn intr_hp2lp_en_3(&mut self) -> crate::FieldWriter<'_, INTR_HP2LP_CONF_3_SPEC, 32, u32> {
        <crate::FieldWriter<'_, INTR_HP2LP_CONF_3_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`INTR_HP2LP_CONF_3` register"]
pub struct INTR_HP2LP_CONF_3_SPEC;
unsafe impl crate::RegisterSpec for INTR_HP2LP_CONF_3_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xffff_ffff;
}
