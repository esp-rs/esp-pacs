#[repr(transparent)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[doc = "Register block"]
pub struct RegisterBlock {
    ptr: *mut u8,
}
unsafe impl Send for RegisterBlock {}
impl RegisterBlock {
    #[doc = "Creates a register block accessor for the given address.\n\n# Safety\n\n`ptr` must point to a register block of this type."]
    #[inline(always)]
    pub const unsafe fn from_ptr(ptr: *mut ()) -> Self {
        Self { ptr: ptr.cast() }
    }
    #[doc = r" Returns the address of the register block."]
    #[inline(always)]
    pub const fn as_ptr(self) -> *mut () {
        self.ptr.cast()
    }
    #[doc = "0x00 - ICM version / date"]
    #[inline(always)]
    pub const fn icm_ver_date(self) -> ICM_VER_DATE {
        unsafe { <ICM_VER_DATE>::from_ptr(self.ptr.wrapping_add(0).cast()) }
    }
    #[doc = "0x04 - ICM clock enable"]
    #[inline(always)]
    pub const fn icm_clk_en(self) -> ICM_CLK_EN {
        unsafe { <ICM_CLK_EN>::from_ptr(self.ptr.wrapping_add(4).cast()) }
    }
    #[doc = "0x08 - Deadlock status"]
    #[inline(always)]
    pub const fn icm_dlock_status(self) -> ICM_DLOCK_STATUS {
        unsafe { <ICM_DLOCK_STATUS>::from_ptr(self.ptr.wrapping_add(8).cast()) }
    }
    #[doc = "0x0c - ICM interrupt raw"]
    #[inline(always)]
    pub const fn icm_int_raw(self) -> ICM_INT_RAW {
        unsafe { <ICM_INT_RAW>::from_ptr(self.ptr.wrapping_add(12).cast()) }
    }
    #[doc = "0x10 - ICM interrupt status"]
    #[inline(always)]
    pub const fn icm_int_st(self) -> ICM_INT_ST {
        unsafe { <ICM_INT_ST>::from_ptr(self.ptr.wrapping_add(16).cast()) }
    }
    #[doc = "0x14 - ICM interrupt enable"]
    #[inline(always)]
    pub const fn icm_int_ena(self) -> ICM_INT_ENA {
        unsafe { <ICM_INT_ENA>::from_ptr(self.ptr.wrapping_add(20).cast()) }
    }
    #[doc = "0x18 - ICM interrupt clear"]
    #[inline(always)]
    pub const fn icm_int_clr(self) -> ICM_INT_CLR {
        unsafe { <ICM_INT_CLR>::from_ptr(self.ptr.wrapping_add(24).cast()) }
    }
    #[doc = "0x1c - Master arbitration priority"]
    #[inline(always)]
    pub const fn icm_mst_arb_priority(self) -> ICM_MST_ARB_PRIORITY {
        unsafe { <ICM_MST_ARB_PRIORITY>::from_ptr(self.ptr.wrapping_add(28).cast()) }
    }
    #[doc = "0x24 - Slave arbitration priority"]
    #[inline(always)]
    pub const fn icm_slv_arb_priority(self) -> ICM_SLV_ARB_PRIORITY {
        unsafe { <ICM_SLV_ARB_PRIORITY>::from_ptr(self.ptr.wrapping_add(36).cast()) }
    }
    #[doc = "0x28 - Master read QoS"]
    #[inline(always)]
    pub const fn icm_mst_arqos(self) -> ICM_MST_ARQOS {
        unsafe { <ICM_MST_ARQOS>::from_ptr(self.ptr.wrapping_add(40).cast()) }
    }
    #[doc = "0x30 - Master write QoS"]
    #[inline(always)]
    pub const fn icm_mst_awqos(self) -> ICM_MST_AWQOS {
        unsafe { <ICM_MST_AWQOS>::from_ptr(self.ptr.wrapping_add(48).cast()) }
    }
    #[doc = "0x38 - SYS address hole address"]
    #[inline(always)]
    pub const fn icm_sys_addrhole_addr(self) -> ICM_SYS_ADDRHOLE_ADDR {
        unsafe { <ICM_SYS_ADDRHOLE_ADDR>::from_ptr(self.ptr.wrapping_add(56).cast()) }
    }
    #[doc = "0x3c - SYS address hole info"]
    #[inline(always)]
    pub const fn icm_sys_addrhole_info(self) -> ICM_SYS_ADDRHOLE_INFO {
        unsafe { <ICM_SYS_ADDRHOLE_INFO>::from_ptr(self.ptr.wrapping_add(60).cast()) }
    }
    #[doc = "0x40 - CPU address hole address"]
    #[inline(always)]
    pub const fn icm_cpu_addrhole_addr(self) -> ICM_CPU_ADDRHOLE_ADDR {
        unsafe { <ICM_CPU_ADDRHOLE_ADDR>::from_ptr(self.ptr.wrapping_add(64).cast()) }
    }
    #[doc = "0x44 - CPU address hole info"]
    #[inline(always)]
    pub const fn icm_cpu_addrhole_info(self) -> ICM_CPU_ADDRHOLE_INFO {
        unsafe { <ICM_CPU_ADDRHOLE_INFO>::from_ptr(self.ptr.wrapping_add(68).cast()) }
    }
    #[doc = "0x48 - Deadlock timeout"]
    #[inline(always)]
    pub const fn icm_dlock_timeout(self) -> ICM_DLOCK_TIMEOUT {
        unsafe { <ICM_DLOCK_TIMEOUT>::from_ptr(self.ptr.wrapping_add(72).cast()) }
    }
    #[doc = "0x50 - RDN ECO control/status"]
    #[inline(always)]
    pub const fn icm_rdn_eco_cs(self) -> ICM_RDN_ECO_CS {
        unsafe { <ICM_RDN_ECO_CS>::from_ptr(self.ptr.wrapping_add(80).cast()) }
    }
    #[doc = "0x54 - RDN ECO low"]
    #[inline(always)]
    pub const fn icm_rdn_eco_low(self) -> ICM_RDN_ECO_LOW {
        unsafe { <ICM_RDN_ECO_LOW>::from_ptr(self.ptr.wrapping_add(84).cast()) }
    }
    #[doc = "0x58 - RDN ECO high"]
    #[inline(always)]
    pub const fn icm_rdn_eco_high(self) -> ICM_RDN_ECO_HIGH {
        unsafe { <ICM_RDN_ECO_HIGH>::from_ptr(self.ptr.wrapping_add(88).cast()) }
    }
}
#[doc = "ICM version / date\n\nRead-write, reset value `0`. Fields: [`R`](icm_ver_date::R), [`W`](icm_ver_date::W)."]
pub type ICM_VER_DATE = crate::Reg<icm_ver_date::ICM_VER_DATE_SPEC>;
#[doc = "ICM version / date"]
pub mod icm_ver_date;
#[doc = "ICM clock enable\n\nRead-write, reset value `0`. Fields: [`R`](icm_clk_en::R), [`W`](icm_clk_en::W)."]
pub type ICM_CLK_EN = crate::Reg<icm_clk_en::ICM_CLK_EN_SPEC>;
#[doc = "ICM clock enable"]
pub mod icm_clk_en;
#[doc = "Deadlock status\n\nRead-only, reset value `0`. Fields: [`R`](icm_dlock_status::R)."]
pub type ICM_DLOCK_STATUS = crate::Reg<icm_dlock_status::ICM_DLOCK_STATUS_SPEC>;
#[doc = "Deadlock status"]
pub mod icm_dlock_status;
#[doc = "ICM interrupt raw\n\nRead-write, reset value `0`. Fields: [`R`](icm_int_raw::R), [`W`](icm_int_raw::W)."]
pub type ICM_INT_RAW = crate::Reg<icm_int_raw::ICM_INT_RAW_SPEC>;
#[doc = "ICM interrupt raw"]
pub mod icm_int_raw;
#[doc = "ICM interrupt status\n\nRead-only, reset value `0`. Fields: [`R`](icm_int_st::R)."]
pub type ICM_INT_ST = crate::Reg<icm_int_st::ICM_INT_ST_SPEC>;
#[doc = "ICM interrupt status"]
pub mod icm_int_st;
#[doc = "ICM interrupt enable\n\nRead-write, reset value `0`. Fields: [`R`](icm_int_ena::R), [`W`](icm_int_ena::W)."]
pub type ICM_INT_ENA = crate::Reg<icm_int_ena::ICM_INT_ENA_SPEC>;
#[doc = "ICM interrupt enable"]
pub mod icm_int_ena;
#[doc = "ICM interrupt clear\n\nWrite-only, reset value `0`. Fields: [`W`](icm_int_clr::W)."]
pub type ICM_INT_CLR = crate::Reg<icm_int_clr::ICM_INT_CLR_SPEC>;
#[doc = "ICM interrupt clear"]
pub mod icm_int_clr;
#[doc = "Master arbitration priority\n\nRead-write, reset value `0`. Fields: [`R`](icm_mst_arb_priority::R), [`W`](icm_mst_arb_priority::W)."]
pub type ICM_MST_ARB_PRIORITY = crate::Reg<icm_mst_arb_priority::ICM_MST_ARB_PRIORITY_SPEC>;
#[doc = "Master arbitration priority"]
pub mod icm_mst_arb_priority;
#[doc = "Slave arbitration priority\n\nRead-write, reset value `0`. Fields: [`R`](icm_slv_arb_priority::R), [`W`](icm_slv_arb_priority::W)."]
pub type ICM_SLV_ARB_PRIORITY = crate::Reg<icm_slv_arb_priority::ICM_SLV_ARB_PRIORITY_SPEC>;
#[doc = "Slave arbitration priority"]
pub mod icm_slv_arb_priority;
#[doc = "Master read QoS\n\nRead-write, reset value `0`. Fields: [`R`](icm_mst_arqos::R), [`W`](icm_mst_arqos::W)."]
pub type ICM_MST_ARQOS = crate::Reg<icm_mst_arqos::ICM_MST_ARQOS_SPEC>;
#[doc = "Master read QoS"]
pub mod icm_mst_arqos;
#[doc = "Master write QoS\n\nRead-write, reset value `0`. Fields: [`R`](icm_mst_awqos::R), [`W`](icm_mst_awqos::W)."]
pub type ICM_MST_AWQOS = crate::Reg<icm_mst_awqos::ICM_MST_AWQOS_SPEC>;
#[doc = "Master write QoS"]
pub mod icm_mst_awqos;
#[doc = "SYS address hole address\n\nRead-only, reset value `0`. Fields: [`R`](icm_sys_addrhole_addr::R)."]
pub type ICM_SYS_ADDRHOLE_ADDR = crate::Reg<icm_sys_addrhole_addr::ICM_SYS_ADDRHOLE_ADDR_SPEC>;
#[doc = "SYS address hole address"]
pub mod icm_sys_addrhole_addr;
#[doc = "SYS address hole info\n\nRead-only, reset value `0`. Fields: [`R`](icm_sys_addrhole_info::R)."]
pub type ICM_SYS_ADDRHOLE_INFO = crate::Reg<icm_sys_addrhole_info::ICM_SYS_ADDRHOLE_INFO_SPEC>;
#[doc = "SYS address hole info"]
pub mod icm_sys_addrhole_info;
#[doc = "CPU address hole address\n\nRead-only, reset value `0`. Fields: [`R`](icm_cpu_addrhole_addr::R)."]
pub type ICM_CPU_ADDRHOLE_ADDR = crate::Reg<icm_cpu_addrhole_addr::ICM_CPU_ADDRHOLE_ADDR_SPEC>;
#[doc = "CPU address hole address"]
pub mod icm_cpu_addrhole_addr;
#[doc = "CPU address hole info\n\nRead-only, reset value `0`. Fields: [`R`](icm_cpu_addrhole_info::R)."]
pub type ICM_CPU_ADDRHOLE_INFO = crate::Reg<icm_cpu_addrhole_info::ICM_CPU_ADDRHOLE_INFO_SPEC>;
#[doc = "CPU address hole info"]
pub mod icm_cpu_addrhole_info;
#[doc = "Deadlock timeout\n\nRead-write, reset value `0`. Fields: [`R`](icm_dlock_timeout::R), [`W`](icm_dlock_timeout::W)."]
pub type ICM_DLOCK_TIMEOUT = crate::Reg<icm_dlock_timeout::ICM_DLOCK_TIMEOUT_SPEC>;
#[doc = "Deadlock timeout"]
pub mod icm_dlock_timeout;
#[doc = "RDN ECO control/status\n\nRead-write, reset value `0`. Fields: [`R`](icm_rdn_eco_cs::R), [`W`](icm_rdn_eco_cs::W)."]
pub type ICM_RDN_ECO_CS = crate::Reg<icm_rdn_eco_cs::ICM_RDN_ECO_CS_SPEC>;
#[doc = "RDN ECO control/status"]
pub mod icm_rdn_eco_cs;
#[doc = "RDN ECO low\n\nRead-write, reset value `0`. Fields: [`R`](icm_rdn_eco_low::R), [`W`](icm_rdn_eco_low::W)."]
pub type ICM_RDN_ECO_LOW = crate::Reg<icm_rdn_eco_low::ICM_RDN_ECO_LOW_SPEC>;
#[doc = "RDN ECO low"]
pub mod icm_rdn_eco_low;
#[doc = "RDN ECO high\n\nRead-write, reset value `0`. Fields: [`R`](icm_rdn_eco_high::R), [`W`](icm_rdn_eco_high::W)."]
pub type ICM_RDN_ECO_HIGH = crate::Reg<icm_rdn_eco_high::ICM_RDN_ECO_HIGH_SPEC>;
#[doc = "RDN ECO high"]
pub mod icm_rdn_eco_high;
