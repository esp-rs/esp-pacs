#[doc = "Register `DMA_IN_LINK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_IN_LINK` writer"]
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
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first receive descriptor's address."]
    #[inline(always)]
    pub fn inlink_addr(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x000f_ffff)
    }
    #[doc = "Bit 20 - This is the enable bit to return to current receive descriptor's address, when there are some errors in current packet."]
    #[inline(always)]
    pub fn inlink_auto_ret(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 20) & 1) != 0)
    }
    #[doc = "Bit 28 - Set this bit to stop dealing with the receive descriptors."]
    #[inline(always)]
    pub fn inlink_stop(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 28) & 1) != 0)
    }
    #[doc = "Bit 29 - Set this bit to start dealing with the receive descriptors."]
    #[inline(always)]
    pub fn inlink_start(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bit 30 - Set this bit to restart new receive descriptors."]
    #[inline(always)]
    pub fn inlink_restart(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - 1: the receive descriptor's FSM is in idle state. 0: the receive descriptor's FSM is working."]
    #[inline(always)]
    pub fn inlink_park(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 31) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:19 - This register is used to specify the least significant 20 bits of the first receive descriptor's address."]
    #[inline(always)]
    pub fn inlink_addr(&mut self) -> crate::FieldWriter<'_, DMA_IN_LINK_SPEC, 20, u32> {
        <crate::FieldWriter<'_, DMA_IN_LINK_SPEC, 20, u32>>::new(self, 0)
    }
    #[doc = "Bit 20 - This is the enable bit to return to current receive descriptor's address, when there are some errors in current packet."]
    #[inline(always)]
    pub fn inlink_auto_ret(&mut self) -> crate::BitWriter<'_, DMA_IN_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_IN_LINK_SPEC>>::new(self, 20)
    }
    #[doc = "Bit 28 - Set this bit to stop dealing with the receive descriptors."]
    #[inline(always)]
    pub fn inlink_stop(&mut self) -> crate::BitWriter<'_, DMA_IN_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_IN_LINK_SPEC>>::new(self, 28)
    }
    #[doc = "Bit 29 - Set this bit to start dealing with the receive descriptors."]
    #[inline(always)]
    pub fn inlink_start(&mut self) -> crate::BitWriter<'_, DMA_IN_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_IN_LINK_SPEC>>::new(self, 29)
    }
    #[doc = "Bit 30 - Set this bit to restart new receive descriptors."]
    #[inline(always)]
    pub fn inlink_restart(&mut self) -> crate::BitWriter<'_, DMA_IN_LINK_SPEC> {
        <crate::BitWriter<'_, DMA_IN_LINK_SPEC>>::new(self, 30)
    }
}
#[doc = "`DMA_IN_LINK` register"]
pub struct DMA_IN_LINK_SPEC;
unsafe impl crate::RegisterSpec for DMA_IN_LINK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0010_0000;
}
