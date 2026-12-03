#[doc = "Register `TX_ARB_WEIGHT_OPT_DIR_CH0` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `TX_ARB_WEIGHT_OPT_DIR_CH0` writer"]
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
    #[doc = "Bit 0 - reserved"]
    #[inline(always)]
    pub fn tx_arb_weight_opt_dis_ch0(&self) -> crate::BitReader {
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
    #[doc = "Bit 0 - reserved"]
    #[inline(always)]
    pub fn tx_arb_weight_opt_dis_ch0(
        &mut self,
    ) -> crate::BitWriter<'_, TX_ARB_WEIGHT_OPT_DIR_CH0_SPEC> {
        <crate::BitWriter<'_, TX_ARB_WEIGHT_OPT_DIR_CH0_SPEC>>::new(self, 0)
    }
}
#[doc = "`TX_ARB_WEIGHT_OPT_DIR_CH0` register"]
pub struct TX_ARB_WEIGHT_OPT_DIR_CH0_SPEC;
unsafe impl crate::RegisterSpec for TX_ARB_WEIGHT_OPT_DIR_CH0_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
