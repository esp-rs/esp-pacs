#[doc = "Register `OUT_PRI` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `OUT_PRI` writer"]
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
    #[doc = "Bits 0:3 - The priority of Tx channel0. The larger of the value the higher of the priority."]
    #[inline(always)]
    pub fn tx_pri(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x0f) as u8)
    }
    #[doc = "Bits 4:7 - The weight of Tx channel0"]
    #[inline(always)]
    pub fn tx_ch_arb_weigh(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 4) & 0x0f) as u8)
    }
    #[doc = "Bit 8 - 0: mean not optimazation weight function ,1: mean optimazation"]
    #[inline(always)]
    pub fn tx_arb_weigh_opt_dir(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:3 - The priority of Tx channel0. The larger of the value the higher of the priority."]
    #[inline(always)]
    pub fn tx_pri(&mut self) -> crate::FieldWriter<'_, OUT_PRI_SPEC, 4> {
        <crate::FieldWriter<'_, OUT_PRI_SPEC, 4>>::new(self, 0)
    }
    #[doc = "Bits 4:7 - The weight of Tx channel0"]
    #[inline(always)]
    pub fn tx_ch_arb_weigh(&mut self) -> crate::FieldWriter<'_, OUT_PRI_SPEC, 4> {
        <crate::FieldWriter<'_, OUT_PRI_SPEC, 4>>::new(self, 4)
    }
    #[doc = "Bit 8 - 0: mean not optimazation weight function ,1: mean optimazation"]
    #[inline(always)]
    pub fn tx_arb_weigh_opt_dir(&mut self) -> crate::BitWriter<'_, OUT_PRI_SPEC> {
        <crate::BitWriter<'_, OUT_PRI_SPEC>>::new(self, 8)
    }
}
#[doc = "`OUT_PRI` register"]
pub struct OUT_PRI_SPEC;
unsafe impl crate::RegisterSpec for OUT_PRI_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
