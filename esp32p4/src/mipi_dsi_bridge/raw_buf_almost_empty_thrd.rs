#[doc = "Register `RAW_BUF_ALMOST_EMPTY_THRD` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RAW_BUF_ALMOST_EMPTY_THRD` writer"]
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
    #[doc = "Bits 0:10 - this field configures the fifo almost empty threshold, is valid only when dmac as flow controller"]
    #[inline(always)]
    pub fn dsi_raw_buf_almost_empty_thrd(&self) -> crate::FieldReader<u16> {
        <crate::FieldReader<u16>>::new((self.bits & 0x07ff) as u16)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:10 - this field configures the fifo almost empty threshold, is valid only when dmac as flow controller"]
    #[inline(always)]
    pub fn dsi_raw_buf_almost_empty_thrd(
        &mut self,
    ) -> crate::FieldWriter<'_, RAW_BUF_ALMOST_EMPTY_THRD_SPEC, 11, u16> {
        <crate::FieldWriter<'_, RAW_BUF_ALMOST_EMPTY_THRD_SPEC, 11, u16>>::new(self, 0)
    }
}
#[doc = "`RAW_BUF_ALMOST_EMPTY_THRD` register"]
pub struct RAW_BUF_ALMOST_EMPTY_THRD_SPEC;
unsafe impl crate::RegisterSpec for RAW_BUF_ALMOST_EMPTY_THRD_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x0200;
}
