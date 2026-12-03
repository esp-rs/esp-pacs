#[doc = "Register `BACKUP_BUS_PMS_MONITOR_2` reader"]
#[repr(transparent)]
pub struct R {
    bits: u32,
}
impl R {
    #[doc = r" Reads raw bits from register."]
    #[inline(always)]
    pub const fn bits(&self) -> u32 {
        self.bits
    }
    #[doc = "Bit 0 - Record BackUp illegal access interrupt state."]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_intr(&self) -> crate::BitReader {
        <crate::BitReader>::new((self.bits & 1) != 0)
    }
    #[doc = "Bits 1:2 - Record htrans when BackUp initate illegal access."]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_htrans(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 1) & 3) as u8)
    }
    #[doc = "Bits 3:5 - Record access type when BackUp initate illegal access."]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_hsize(&self) -> crate::FieldReader {
        <crate::FieldReader>::new(((self.bits >> 3) & 7) as u8)
    }
    #[doc = "Bit 6 - Record access direction when BackUp initiate illegal access."]
    #[inline(always)]
    pub fn backup_bus_pms_monitor_violate_status_hwrite(&self) -> crate::BitReader {
        <crate::BitReader>::new(((self.bits >> 6) & 1) != 0)
    }
}
#[doc = "`BACKUP_BUS_PMS_MONITOR_2` register"]
pub struct BACKUP_BUS_PMS_MONITOR_2_SPEC;
unsafe impl crate::RegisterSpec for BACKUP_BUS_PMS_MONITOR_2_SPEC {
    type Ux = u32;
    type Access = crate::ReadOnly;
    type R = R;
    type W = ();
}
