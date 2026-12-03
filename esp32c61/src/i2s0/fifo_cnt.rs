#[doc = "Register `FIFO_CNT` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FIFO_CNT` writer"]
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
    #[doc = "Bits 0:30 - tx fifo counter value."]
    #[inline(always)]
    pub fn tx_fifo_cnt(&self) -> crate::FieldReader<u32> {
        <crate::FieldReader<u32>>::new(self.bits & 0x7fff_ffff)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 31 - Set this bit to reset tx fifo counter."]
    #[inline(always)]
    pub fn tx_fifo_cnt_rst(&mut self) -> crate::BitWriter<'_, FIFO_CNT_SPEC> {
        <crate::BitWriter<'_, FIFO_CNT_SPEC>>::new(self, 31)
    }
}
#[doc = "`FIFO_CNT` register"]
pub struct FIFO_CNT_SPEC;
unsafe impl crate::RegisterSpec for FIFO_CNT_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
