#[doc = "Register `FILTER_COMPARATOR_CONTROL` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
#[doc = "Register `FILTER_COMPARATOR_CONTROL` writer"]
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
    #[doc = "Bit 0 - Configures the input of the primary comparator for matching: \\\\0: iaddr \\\\1: tval\\\\"]
    #[inline(always)]
    pub fn p_input(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 2:4 - Configures the function for the primary comparator. \\\\0: Equal, \\\\1: Not equal, \\\\2: Less than, \\\\3: Less than or equal, \\\\4: Greater than, \\\\5: Greater than or equal, \\\\Other: Always match"]
    #[inline(always)]
    pub fn p_function(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 2) & 7) as u8)
    }
    #[doc = "Bit 5 - Configure whether to explicitly report an instruction address matched against the primary comparator. \\\\0:Not report \\\\1:Report"]
    #[inline(always)]
    pub fn p_notify(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 5) & 1) != 0)
    }
    #[doc = "Bit 8 - Configures the input of the secondary comparator for matching: \\\\0: iaddr \\\\1: tval\\\\"]
    #[inline(always)]
    pub fn s_input(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 8) & 1) != 0)
    }
    #[doc = "Bits 10:12 - Configures the function for the secondary comparator. \\\\0: Equal, \\\\1: Not equal, \\\\2: Less than, \\\\3: Less than or equal, \\\\4: Greater than, \\\\5: Greater than or equal, \\\\Other: Always match"]
    #[inline(always)]
    pub fn s_function(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 10) & 7) as u8)
    }
    #[doc = "Bit 13 - Generate a trace packet explicitly reporting the address that cause the secondary match"]
    #[inline(always)]
    pub fn s_notify(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 13) & 1) != 0)
    }
    #[doc = "Bits 16:17 - Configures the comparator match mode: \\\\0: Only the primary comparator matches \\\\1: Both primary and secondary comparator matches(P\\&\\&S) \\\\ 2:Neither primary or secondary comparator matches !(P\\&\\&S) \\\\3: Start filtering when the primary comparator matches and stop filtering when the secondary comparator matches\\\\"]
    #[inline(always)]
    pub fn match_mode(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 16) & 3) as u8)
    }
}
impl W {
    #[doc = "Writes raw bits to the register.\n\n# Safety\n\nPassing incorrect value can cause undefined behaviour. See reference manual"]
    #[inline(always)]
    pub unsafe fn bits(&mut self, bits: u32) -> &mut Self {
        self.bits = bits;
        self
    }
    #[doc = "Bit 0 - Configures the input of the primary comparator for matching: \\\\0: iaddr \\\\1: tval\\\\"]
    #[inline(always)]
    pub fn p_input(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 0)
    }
    #[doc = "Bits 2:4 - Configures the function for the primary comparator. \\\\0: Equal, \\\\1: Not equal, \\\\2: Less than, \\\\3: Less than or equal, \\\\4: Greater than, \\\\5: Greater than or equal, \\\\Other: Always match"]
    #[inline(always)]
    pub fn p_function(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3>>::new(self, 2)
    }
    #[doc = "Bit 5 - Configure whether to explicitly report an instruction address matched against the primary comparator. \\\\0:Not report \\\\1:Report"]
    #[inline(always)]
    pub fn p_notify(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 5)
    }
    #[doc = "Bit 8 - Configures the input of the secondary comparator for matching: \\\\0: iaddr \\\\1: tval\\\\"]
    #[inline(always)]
    pub fn s_input(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 8)
    }
    #[doc = "Bits 10:12 - Configures the function for the secondary comparator. \\\\0: Equal, \\\\1: Not equal, \\\\2: Less than, \\\\3: Less than or equal, \\\\4: Greater than, \\\\5: Greater than or equal, \\\\Other: Always match"]
    #[inline(always)]
    pub fn s_function(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 3>>::new(self, 10)
    }
    #[doc = "Bit 13 - Generate a trace packet explicitly reporting the address that cause the secondary match"]
    #[inline(always)]
    pub fn s_notify(&mut self) -> crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC> {
        <crate::BitWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC>>::new(self, 13)
    }
    #[doc = "Bits 16:17 - Configures the comparator match mode: \\\\0: Only the primary comparator matches \\\\1: Both primary and secondary comparator matches(P\\&\\&S) \\\\ 2:Neither primary or secondary comparator matches !(P\\&\\&S) \\\\3: Start filtering when the primary comparator matches and stop filtering when the secondary comparator matches\\\\"]
    #[inline(always)]
    pub fn match_mode(&mut self) -> crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 2> {
        <crate::FieldWriter<'_, FILTER_COMPARATOR_CONTROL_SPEC, 2>>::new(self, 16)
    }
}
#[doc = "`FILTER_COMPARATOR_CONTROL` register"]
pub struct FILTER_COMPARATOR_CONTROL_SPEC;
unsafe impl crate::RegisterSpec for FILTER_COMPARATOR_CONTROL_SPEC {
    type Ux = u32;
    type Access = crate::ReadWrite;
    type R = R;
    type W = W;
}
