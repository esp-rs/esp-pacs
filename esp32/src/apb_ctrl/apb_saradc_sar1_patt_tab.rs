#[doc = "Register `APB_SARADC_SAR1_PATT_TAB%s` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_SARADC_SAR1_PATT_TAB%s` writer"]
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
    #[doc = "Bits 0:31 - item 0 ~ 3 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub fn saradc_sar1_patt_tab1(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:31 - item 0 ~ 3 for pattern table 1 (each item one byte)"]
    #[inline(always)]
    pub fn saradc_sar1_patt_tab1(
        &mut self,
    ) -> crate::FieldWriter<'_, APB_SARADC_SAR1_PATT_TAB_SPEC, 32, u32> {
        <crate::FieldWriter<'_, APB_SARADC_SAR1_PATT_TAB_SPEC, 32, u32>>::new(self, 0)
    }
}
#[doc = "`APB_SARADC_SAR1_PATT_TAB%s` register"]
pub struct APB_SARADC_SAR1_PATT_TAB_SPEC;
unsafe impl crate::RegisterSpec for APB_SARADC_SAR1_PATT_TAB_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0f0f_0f0f;
}
