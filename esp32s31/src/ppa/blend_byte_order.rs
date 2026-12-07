#[doc = "Register `BLEND_BYTE_ORDER` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `BLEND_BYTE_ORDER` writer"]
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
    #[doc = "Bit 0 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn blend0_rx_byte_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn blend1_rx_byte_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
    #[doc = "Bit 2 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn blend0_rx_rgb_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bit 3 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn blend1_rx_rgb_swap_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 3) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn blend0_rx_byte_swap_en(&mut self) -> crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Set this bit to 1 the data into Rx channel 0 would be swapped in byte. The Byte0 and Byte1 would be swapped while byte 2 and byte 3 would be swappped."]
    #[inline(always)]
    pub fn blend1_rx_byte_swap_en(&mut self) -> crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 2 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn blend0_rx_rgb_swap_en(&mut self) -> crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC>>::new(self, 2)
    }
    #[doc = "Bit 3 - Set this bit to 1 the data into Rx channel 0 would be swapped in rgb. It means rgb would be swap to bgr."]
    #[inline(always)]
    pub fn blend1_rx_rgb_swap_en(&mut self) -> crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC> {
        <crate::BitWriter<'_, BLEND_BYTE_ORDER_SPEC>>::new(self, 3)
    }
}
#[doc = "`BLEND_BYTE_ORDER` register"]
pub struct BLEND_BYTE_ORDER_SPEC;
unsafe impl crate::RegisterSpec for BLEND_BYTE_ORDER_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
