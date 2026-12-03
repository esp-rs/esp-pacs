#[doc = "Register `ECO_CELL_CTRL_48` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `ECO_CELL_CTRL_48` writer"]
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
    #[doc = "Bit 0 - Reserved."]
    #[inline(always)]
    pub fn rdn_result_48(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn rdn_ena_48(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 1) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 1 - Reserved."]
    #[inline(always)]
    pub fn rdn_ena_48(&mut self) -> crate::BitWriter<'_, ECO_CELL_CTRL_48_SPEC> {
        <crate::BitWriter<'_, ECO_CELL_CTRL_48_SPEC>>::new(self, 1)
    }
}
#[doc = "`ECO_CELL_CTRL_48` register"]
pub struct ECO_CELL_CTRL_48_SPEC;
unsafe impl crate::RegisterSpec for ECO_CELL_CTRL_48_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
