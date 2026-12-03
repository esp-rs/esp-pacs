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
    #[doc = "Bits 0:6 - Configures to select a pin from the 29 GPIO pins to connect the input signal %s.\\\\ 0: Select GPIO0\\\\ 1: Select GPIO1\\\\ ......\\\\ 27: Select GPIO27\\\\ 28: Select GPIO28\\\\ Or\\\\ 0x40: A constantly high input\\\\ 0x60: A constantly low input\\\\"]
    #[inline(always)]
    pub fn in_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x7f) as u8)
    }
    #[doc = "Bit 7 - Configures whether or not to invert the input value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn in_inv_sel(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 7) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures whether or not to route signals via GPIO matrix.\\\\ 0: Bypass GPIO matrix, i.e., connect signals directly to peripheral configured in IO MUX.\\\\ 1: Route signals via GPIO matrix.\\\\"]
    #[inline(always)]
    pub fn sel(&self) -> crate::BitReader {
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
    #[doc = "Bits 0:6 - Configures to select a pin from the 29 GPIO pins to connect the input signal %s.\\\\ 0: Select GPIO0\\\\ 1: Select GPIO1\\\\ ......\\\\ 27: Select GPIO27\\\\ 28: Select GPIO28\\\\ Or\\\\ 0x40: A constantly high input\\\\ 0x60: A constantly low input\\\\"]
    #[inline(always)]
    pub fn in_sel(&mut self) -> crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 7> {
        <crate::FieldWriter<'_, FUNC_IN_SEL_CFG_SPEC, 7>>::new(self, 0)
    }
    #[doc = "Bit 7 - Configures whether or not to invert the input value.\\\\ 0: Not invert\\\\ 1: Invert\\\\"]
    #[inline(always)]
    pub fn in_inv_sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 7)
    }
    #[doc = "Bit 8 - Configures whether or not to route signals via GPIO matrix.\\\\ 0: Bypass GPIO matrix, i.e., connect signals directly to peripheral configured in IO MUX.\\\\ 1: Route signals via GPIO matrix.\\\\"]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC> {
        <crate::BitWriter<'_, FUNC_IN_SEL_CFG_SPEC>>::new(self, 8)
    }
}
#[doc = "`FUNC%s_IN_SEL_CFG` register"]
pub struct FUNC_IN_SEL_CFG_SPEC;
unsafe impl crate::RegisterSpec for FUNC_IN_SEL_CFG_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x60;
}
