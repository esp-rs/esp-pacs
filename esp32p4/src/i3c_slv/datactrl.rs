#[doc = "Register `DATACTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `DATACTRL` writer"]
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
    #[doc = "Bits 4:5 - Trigger level for tx emptiness when FIFOed, Affects interrupt and DMA(if enabled). The defaults is 3"]
    #[inline(always)]
    pub fn txtrig(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 3) as u8)
    }
    #[doc = "Bits 6:7 - Trigger level for rx fulless when FIFOed, Affects interrupt and DMA(if enabled). The defaults is 3"]
    #[inline(always)]
    pub fn rxtrig(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 6) & 3) as u8)
    }
    #[doc = "Bits 16:20 - NA"]
    #[inline(always)]
    pub fn txcount(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 0x1f) as u8)
    }
    #[doc = "Bits 24:28 - NA"]
    #[inline(always)]
    pub fn rxcount(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 24) & 0x1f) as u8)
    }
    #[doc = "Bit 30 - NA"]
    #[inline(always)]
    pub fn txfull(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 30) & 1) != 0)
    }
    #[doc = "Bit 31 - NA"]
    #[inline(always)]
    pub fn rxempty(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Flushes the from-bus buffer/FIFO. Not normally used"]
    #[inline(always)]
    pub fn flushtb(&mut self) -> crate::BitWriter<'_, DATACTRL_SPEC> {
        <crate::BitWriter<'_, DATACTRL_SPEC>>::new(self, 0)
    }
    #[doc = "Bit 1 - Flushes the to-bus buffer/FIFO. Used when Master terminates a to-bus (read) message prematurely"]
    #[inline(always)]
    pub fn flushfb(&mut self) -> crate::BitWriter<'_, DATACTRL_SPEC> {
        <crate::BitWriter<'_, DATACTRL_SPEC>>::new(self, 1)
    }
    #[doc = "Bit 3 - If this bit is not written 1, the register bits from 7 to 4 are not changed on write."]
    #[inline(always)]
    pub fn unlock(&mut self) -> crate::BitWriter<'_, DATACTRL_SPEC> {
        <crate::BitWriter<'_, DATACTRL_SPEC>>::new(self, 3)
    }
    #[doc = "Bits 4:5 - Trigger level for tx emptiness when FIFOed, Affects interrupt and DMA(if enabled). The defaults is 3"]
    #[inline(always)]
    pub fn txtrig(&mut self) -> crate::FieldWriter<'_, DATACTRL_SPEC, 2> {
        <crate::FieldWriter<'_, DATACTRL_SPEC, 2>>::new(self, 4)
    }
    #[doc = "Bits 6:7 - Trigger level for rx fulless when FIFOed, Affects interrupt and DMA(if enabled). The defaults is 3"]
    #[inline(always)]
    pub fn rxtrig(&mut self) -> crate::FieldWriter<'_, DATACTRL_SPEC, 2> {
        <crate::FieldWriter<'_, DATACTRL_SPEC, 2>>::new(self, 6)
    }
}
#[doc = "`DATACTRL` register"]
pub struct DATACTRL_SPEC;
unsafe impl crate::RegisterSpec for DATACTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0xb0;
}
