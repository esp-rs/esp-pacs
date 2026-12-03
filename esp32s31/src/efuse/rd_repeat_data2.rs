#[doc = "Register `RD_REPEAT_DATA2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `RD_REPEAT_DATA2` writer"]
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
    #[doc = "Bits 0:4 - Represents the purpose of Key0."]
    #[inline(always)]
    pub fn key_purpose_0(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 0x1f) as u8)
    }
    #[doc = "Bits 5:9 - Represents the purpose of Key1."]
    #[inline(always)]
    pub fn key_purpose_1(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 5) & 0x1f) as u8)
    }
    #[doc = "Bits 10:14 - Represents the purpose of Key2."]
    #[inline(always)]
    pub fn key_purpose_2(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 0x1f) as u8)
    }
    #[doc = "Bits 15:19 - Represents the purpose of Key3."]
    #[inline(always)]
    pub fn key_purpose_3(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 15) & 0x1f) as u8)
    }
    #[doc = "Bits 20:24 - Represents the purpose of Key4."]
    #[inline(always)]
    pub fn key_purpose_4(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 20) & 0x1f) as u8)
    }
    #[doc = "Bit 25 - Represents whether permanently turn on ECC const-time mode. \\\\ 1: turn on\\\\ 0: turn off\\\\"]
    #[inline(always)]
    pub fn ecc_force_const_time(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 25) & 1) != 0)
    }
    #[doc = "Bit 26 - Represents whether permanently turn off ECDSA software set KEY.\\\\ 1: turn off\\\\ 0: turn on\\\\"]
    #[inline(always)]
    pub fn ecdsa_disable_soft_k(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 26) & 1) != 0)
    }
    #[doc = "Bits 27:28 - Represents the spa secure level by configuring the clock random divide mode."]
    #[inline(always)]
    pub fn sec_dpa_level(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 27) & 3) as u8)
    }
    #[doc = "Bit 29 - Represents whether to enable xts clock anti-dpa attack function.\\\\0: Disabled. \\\\1: Enabled\\\\"]
    #[inline(always)]
    pub fn xts_dpa_clk_enable(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 29) & 1) != 0)
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn rd_reserve_0_126(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 30) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 30:31"]
    #[inline(always)]
    pub fn rd_reserve_0_126(&mut self) -> crate::FieldWriter<'_, RD_REPEAT_DATA2_SPEC, 2> {
        <crate::FieldWriter<'_, RD_REPEAT_DATA2_SPEC, 2>>::new(self, 30)
    }
}
#[doc = "`RD_REPEAT_DATA2` register"]
pub struct RD_REPEAT_DATA2_SPEC;
unsafe impl crate::RegisterSpec for RD_REPEAT_DATA2_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
