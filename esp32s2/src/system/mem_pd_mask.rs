#[doc = "Register `MEM_PD_MASK` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `MEM_PD_MASK` writer"]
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
    #[doc = "Bit 0 - Set this bit to allow the memory to work as usual when the chip enters the light-sleep state."]
    #[inline(always)]
    pub fn lslp_mem_pd_mask(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set this bit to allow the memory to work as usual when the chip enters the light-sleep state."]
    #[inline(always)]
    pub fn lslp_mem_pd_mask(&mut self) -> crate::BitWriter<'_, MEM_PD_MASK_SPEC> {
        <crate::BitWriter<'_, MEM_PD_MASK_SPEC>>::new(self, 0)
    }
}
#[doc = "`MEM_PD_MASK` register"]
pub struct MEM_PD_MASK_SPEC;
unsafe impl crate::RegisterSpec for MEM_PD_MASK_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x01;
}
