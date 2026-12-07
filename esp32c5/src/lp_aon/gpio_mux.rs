#[doc = "Register `GPIO_MUX` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `GPIO_MUX` writer"]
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
    #[doc = "Bits 0:7 - select the lp io 0~7 controlled by hp iomux or lp iomux 1: controlled by lp iomux 0: controlled by hp iomux"]
    #[inline(always)]
    pub fn sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0xff) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:7 - select the lp io 0~7 controlled by hp iomux or lp iomux 1: controlled by lp iomux 0: controlled by hp iomux"]
    #[inline(always)]
    pub fn sel(&mut self) -> crate::FieldWriter<'_, GPIO_MUX_SPEC, 8> {
        <crate::FieldWriter<'_, GPIO_MUX_SPEC, 8>>::new(self, 0)
    }
}
#[doc = "`GPIO_MUX` register"]
pub struct GPIO_MUX_SPEC;
unsafe impl crate::RegisterSpec for GPIO_MUX_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
