#[doc = "Register `APB_PERIPHERAL_1` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `APB_PERIPHERAL_1` writer"]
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
    #[doc = "Bit 0 - Setting to 1 splits the data phase of the last access and the address phase of following access."]
    #[inline(always)]
    pub fn apb_peripheral_split_burst(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Setting to 1 splits the data phase of the last access and the address phase of following access."]
    #[inline(always)]
    pub fn apb_peripheral_split_burst(&mut self) -> crate::BitWriter<'_, APB_PERIPHERAL_1_SPEC> {
        <crate::BitWriter<'_, APB_PERIPHERAL_1_SPEC>>::new(self, 0)
    }
}
#[doc = "`APB_PERIPHERAL_1` register"]
pub struct APB_PERIPHERAL_1_SPEC;
unsafe impl crate::RegisterSpec for APB_PERIPHERAL_1_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
