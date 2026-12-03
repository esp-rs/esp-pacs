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
    #[doc = "Bits 0:5 - Configures to select a signal 0 (0 <= 0 < 32) from 32 peripheral signals to be output from LP_GPIO%s.\\\\ 0: Select signal 0\\\\ 1: Select signal 1\\\\ ......\\\\ 30: Select signal 30\\\\ 31: Select signal 31\\\\ Or\\\\ 32: Bit %s of LP_GPIO_OUT_REG and LP_GPIO_ENABLE_REG are selected as the output value and output enable. For the detailed signal list, see Table <a href=tab:iomuxgpio-periph-signals-via-gpio-matrix\">link</a>. \""]
    #[inline(always)]
    pub fn func_out_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x3f) as u8)
    }
    #[doc = "Bit 6 - Configures whether or not to invert the output value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_out_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
    #[doc = "Bit 7 - Configures to select the source of output enable signal.\\\\ 0: Use output enable signal from peripheral.\\\\ 1: Force the output enable signal to be sourced from bit %s of LP_GPIO_ENABLE_REG. \\\\"]
    #[inline(always)]
    pub fn func_oe_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to invert the output enable signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_oe_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:5 - Configures to select a signal 0 (0 <= 0 < 32) from 32 peripheral signals to be output from LP_GPIO%s.\\\\ 0: Select signal 0\\\\ 1: Select signal 1\\\\ ......\\\\ 30: Select signal 30\\\\ 31: Select signal 31\\\\ Or\\\\ 32: Bit %s of LP_GPIO_OUT_REG and LP_GPIO_ENABLE_REG are selected as the output value and output enable. For the detailed signal list, see Table <a href=tab:iomuxgpio-periph-signals-via-gpio-matrix\">link</a>. \""]
    #[inline(always)]
    pub fn func_out_sel(&mut self) -> crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 6> {
        <crate::FieldWriter<'_, FUNC_OUT_SEL_CFG_SPEC, 6>>::new(self, 0)
    }
    #[doc = "Bit 6 - Configures whether or not to invert the output value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_out_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 6)
    }
    #[doc = "Bit 7 - Configures to select the source of output enable signal.\\\\ 0: Use output enable signal from peripheral.\\\\ 1: Force the output enable signal to be sourced from bit %s of LP_GPIO_ENABLE_REG. \\\\"]
    #[inline(always)]
    pub fn func_oe_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to invert the output enable signal.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_oe_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_OUT_SEL_CFG_SPEC>>::new(self, 8)
    }
}
#[doc = "`FUNC%s_OUT_SEL_CFG` register"]
pub struct FUNC_OUT_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_OUT_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x20;
}
