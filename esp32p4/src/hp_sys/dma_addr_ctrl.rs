#[doc = "Register `DMA_ADDR_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DMA_ADDR_CTRL` writer"]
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
    #[doc = "Bit 0 - 0 means dma access extmem use 8xxx_xxxx else use 4xxx_xxxx"]
    #[inline(always)]
    pub fn reg_sys_dma_addr_sel(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - 0 means dma access extmem use 8xxx_xxxx else use 4xxx_xxxx"]
    #[inline(always)]
    pub fn reg_sys_dma_addr_sel(&mut self) -> crate::BitWriter<'_, DMA_ADDR_CTRL_SPEC> {
        <crate::BitWriter<'_, DMA_ADDR_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`DMA_ADDR_CTRL` register"]
pub struct DMA_ADDR_CTRL_SPEC;
unsafe impl crate::RegisterSpec for DMA_ADDR_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
