#[doc = "Register `FUNC%s_IN_SEL_CFG` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FUNC%s_IN_SEL_CFG` writer"]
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
    #[doc = "Bits 0:3 - Configures to select a pin from the 8 LP_GPIO pins to connect the input signal %s.\\\\ 0: Select LP_GPIO0\\\\ 1: Select LP_GPIO1\\\\ ......\\\\ 6: Select LP_GPIO6\\\\ 7: Select LP_GPIO7\\\\ Or\\\\ 0x8: A constantly high input\\\\ 0xc: A constantly low input\\\\"]
    #[inline(always)]
    pub fn func_in_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bit 4 - Configures whether or not to invert the input value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_in_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 4) & 1) != 0)
    }
    #[doc = "Bit 5 - Configures whether or not to route signals via LP_GPIO matrix.\\\\ 0: Bypass LP_GPIO matrix, i.e., connect signals directly to peripheral configured in IO MUX.\\\\ 1: Route signals via LP_GPIO matrix.\\\\"]
    #[inline(always)]
    pub fn sig_in_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - Configures to select a pin from the 8 LP_GPIO pins to connect the input signal %s.\\\\ 0: Select LP_GPIO0\\\\ 1: Select LP_GPIO1\\\\ ......\\\\ 6: Select LP_GPIO6\\\\ 7: Select LP_GPIO7\\\\ Or\\\\ 0x8: A constantly high input\\\\ 0xc: A constantly low input\\\\"]
    #[inline(always)]
    pub fn func_in_sel(&mut self) -> crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 4> {
        <crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bit 4 - Configures whether or not to invert the input value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn func_in_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 4)
    }
    #[doc = "Bit 5 - Configures whether or not to route signals via LP_GPIO matrix.\\\\ 0: Bypass LP_GPIO matrix, i.e., connect signals directly to peripheral configured in IO MUX.\\\\ 1: Route signals via LP_GPIO matrix.\\\\"]
    #[inline(always)]
    pub fn sig_in_sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 5)
    }
}
#[doc = "`FUNC%s_IN_SEL_CFG` register"]
pub struct FUNC_IN_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_IN_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x08;
}
