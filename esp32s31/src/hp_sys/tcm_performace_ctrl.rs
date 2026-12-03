#[doc = "Register `TCM_PERFORMACE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TCM_PERFORMACE_CTRL` writer"]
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
    #[doc = "Bit 0 - Set 1 to keep TCM mem enable hold when mem access is busy."]
    #[inline(always)]
    pub fn ahb_to_tcm_mem_en_hold(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - Set 1 to keep TCM mem enable hold when mem access is busy."]
    #[inline(always)]
    pub fn ahb_to_tcm_mem_en_hold(&mut self) -> crate::BitWriter<'_, TCM_PERFORMACE_CTRL_SPEC> {
        <crate::BitWriter<'_, TCM_PERFORMACE_CTRL_SPEC>>::new(self, 0)
    }
}
#[doc = "`TCM_PERFORMACE_CTRL` register"]
pub struct TCM_PERFORMACE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for TCM_PERFORMACE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
