#[doc = "Register `FUNC%s_OUT_SEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FUNC%s_OUT_SEL_CFG` writer"]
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
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn oe_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn oe_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn out_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:8 - reg_gpio_func_out_sel\\[5:1\\]==16 -> output gpio register value to pad"]
    #[inline(always)]
    pub fn out_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x3f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Reserved"]
    #[inline(always)]
    pub fn oe_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Reserved"]
    #[inline(always)]
    pub fn oe_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Reserved"]
    #[inline(always)]
    pub fn out_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:8 - reg_gpio_func_out_sel\\[5:1\\]==16 -> output gpio register value to pad"]
    #[inline(always)]
    pub fn out_sel(&mut self) -> crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 6>>::new(self, 3)
    }
}
#[doc = "`FUNC%s_OUT_SEL_CFG` register"]
pub struct FUNC_OUT_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_OUT_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
