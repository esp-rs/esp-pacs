#[doc = "Register `SEC_CONF` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `SEC_CONF` writer"]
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
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F64M_CLK\\\\ 3: PLL_F96M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(&self) -> crate::FieldReader {
        <crate::FieldReader>::new((self.bits & 3) as u8)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 2) & 1) != 0)
    }
    #[doc = "Bits 3:6 - The denominator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_numinator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 0x0f) as u8)
    }
    #[doc = "Bits 7:10 - The numerator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_denominator(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 7) & 0x0f) as u8)
    }
    #[doc = "Bits 11:14 - The integral part of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_num(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 11) & 0x0f) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bits 0:1 - Configures the clock source for the External Memory Encryption and Decryption module.\\\\ 0(default): XTAL_CLK\\\\ 1: RC_FAST_CLK\\\\ 2: PLL_F64M_CLK\\\\ 3: PLL_F96M_CLK\\\\"]
    #[inline(always)]
    pub fn sec_clk_sel(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 2> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 2>>::new(self, 0)
    }
    #[doc = "Bit 2 - Set 1 to reset sec module"]
    #[inline(always)]
    pub fn sec_rst_en(&mut self) -> crate::BitWriter<'_, SEC_CONF_SPEC> {
        <crate::BitWriter<'_, SEC_CONF_SPEC>>::new(self, 2)
    }
    #[doc = "Bits 3:6 - The denominator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_numinator(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 3)
    }
    #[doc = "Bits 7:10 - The numerator of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_denominator(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 7)
    }
    #[doc = "Bits 11:14 - The integral part of the frequency divider factor of the sec function clock."]
    #[inline(always)]
    pub fn sec_div_num(&mut self) -> crate::FieldWriter<'_, SEC_CONF_SPEC, 4> {
        <crate::FieldWriter<'_, SEC_CONF_SPEC, 4>>::new(self, 11)
    }
}
#[doc = "`SEC_CONF` register"]
pub struct SEC_CONF_SPEC;
unsafe impl crate::RegisterSpec for SEC_CONF_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
