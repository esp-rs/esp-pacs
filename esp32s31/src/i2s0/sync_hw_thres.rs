#[doc = "Register `SYNC_HW_THRES` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SYNC_HW_THRES` writer"]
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
    #[doc = "Bits 0:30 - tx fifo counter difference hardware threshold value, which means that only when difference larger than this threshold will hardware start hardware sync."]
    #[inline(always)]
    pub fn tx_cnt_diff_hw_thres(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bits 0:30 - tx fifo counter difference hardware threshold value, which means that only when difference larger than this threshold will hardware start hardware sync."]
    #[inline(always)]
    pub fn tx_cnt_diff_hw_thres(&mut self) -> crate::FieldWriter<'_, SYNC_HW_THRES_SPEC, 31, u32> {
        <crate::FieldWriter<'_, SYNC_HW_THRES_SPEC, 31, u32>>::new(self, 0)
    }
}
#[doc = "`SYNC_HW_THRES` register"]
pub struct SYNC_HW_THRES_SPEC;
unsafe impl crate::RegisterSpec for SYNC_HW_THRES_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
