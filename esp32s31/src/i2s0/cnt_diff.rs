#[doc = "Register `CNT_DIFF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `CNT_DIFF` writer"]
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
    #[doc = "Bits 0:30 - tx bck counter value."]
    #[inline(always)]
    pub fn tx_cnt_diff(&self) -> crate::FieldReader<u32> {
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
    #[doc = "Bit 31 - Set this bit to reset fifo counter difference."]
    #[inline(always)]
    pub fn tx_cnt_diff_rst(&mut self) -> crate::BitWriter<'_, CNT_DIFF_SPEC> {
        <crate::BitWriter<'_, CNT_DIFF_SPEC>>::new(self, 31)
    }
}
#[doc = "`CNT_DIFF` register"]
pub struct CNT_DIFF_SPEC;
unsafe impl crate::RegisterSpec for CNT_DIFF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
