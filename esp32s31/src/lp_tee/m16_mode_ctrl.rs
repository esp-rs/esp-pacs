#[doc = "Register `M16_MODE_CTRL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `M16_MODE_CTRL` writer"]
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
    #[doc = "Bits 0:1 - Configures M0 security level mode.\\\\ 0: tee_mode \\\\ 1: ree_mode0 \\\\ 2: ree_mode1 \\\\ 3: ree_mode2 \\\\"]
    #[inline(always)]
    pub fn m16_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set 1 to lock m16 tee configuration"]
    #[inline(always)]
    pub fn m16_lock(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures M0 security level mode.\\\\ 0: tee_mode \\\\ 1: ree_mode0 \\\\ 2: ree_mode1 \\\\ 3: ree_mode2 \\\\"]
    #[inline(always)]
    pub fn m16_mode(&mut self) -> crate::FieldWriter<'_, M16_MODE_CTRL_SPEC, 2> {
        <crate::FieldWriter<'_, M16_MODE_CTRL_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set 1 to lock m16 tee configuration"]
    #[inline(always)]
    pub fn m16_lock(&mut self) -> crate::BitWriter<'_, M16_MODE_CTRL_SPEC> {
        <crate::BitWriter<'_, M16_MODE_CTRL_SPEC>>::new(self, 2)
    }
}
#[doc = "`M16_MODE_CTRL` register"]
pub struct M16_MODE_CTRL_SPEC;
unsafe impl crate::RegisterSpec for M16_MODE_CTRL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
    const RESET_VALUE: u32 = 0x03;
}
