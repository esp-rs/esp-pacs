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
    #[doc = "Bits 0:8 - Selection control for GPIO output n. If a value s (0<=s<256) is written to this field, the peripheral output signal s will be connected to GPIO output n. If a value 256 is written to this field, bit n of GPIO_OUT_REG/GPIO_OUT1_REG and GPIO_ENABLE_REG/GPIO_ENABLE1_REG will be selected as the output value and output enable."]
    #[inline(always)]
    pub fn out_sel(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x01ff) as u16)
    }
    #[doc = "Bit 9 - 0: Do not invert the output value; 1: Invert the output value."]
    #[inline(always)]
    pub fn inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 9) & 1) != 0)
    }
    #[doc = "Bit 10 - 0: Use output enable signal from peripheral; 1: Force the output enable signal to be sourced from bit n of GPIO_ENABLE_REG."]
    #[inline(always)]
    pub fn oen_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 10) & 1) != 0)
    }
    #[doc = "Bit 11 - 0: Do not invert the output enable signal; 1: Invert the output enable signal."]
    #[inline(always)]
    pub fn oen_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 11) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:8 - Selection control for GPIO output n. If a value s (0<=s<256) is written to this field, the peripheral output signal s will be connected to GPIO output n. If a value 256 is written to this field, bit n of GPIO_OUT_REG/GPIO_OUT1_REG and GPIO_ENABLE_REG/GPIO_ENABLE1_REG will be selected as the output value and output enable."]
    #[inline(always)]
    pub fn out_sel(&mut self) -> crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 9, u16> {
        <crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 9, u16>>::new(self, 0)
    }
    #[doc = "Bit 9 - 0: Do not invert the output value; 1: Invert the output value."]
    #[inline(always)]
    pub fn inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 9)
    }
    #[doc = "Bit 10 - 0: Use output enable signal from peripheral; 1: Force the output enable signal to be sourced from bit n of GPIO_ENABLE_REG."]
    #[inline(always)]
    pub fn oen_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 10)
    }
    #[doc = "Bit 11 - 0: Do not invert the output enable signal; 1: Invert the output enable signal."]
    #[inline(always)]
    pub fn oen_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 11)
    }
}
#[doc = "`FUNC%s_OUT_SEL_CFG` register"]
pub struct FUNC_OUT_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_OUT_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0100;
}
