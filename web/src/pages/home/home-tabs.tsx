import { useQuery } from '@tanstack/react-query'
import { Link, useNavigate } from '@tanstack/react-router'
import { Tabs, TabsList, TabsPanel, TabsTab } from '@ui-sdk/react/tabs'
import { myProjectsQuery } from '@/entities/home/home-queries'
import { HOME_VIEWS, VIEW_LABEL } from '@/entities/home/views'
import type { HomeView } from '@/shared/api/client'
import { cn } from '@/shared/lib/utils'
import { IssueList } from './issue-list'

const AssignedCount = () => {
  const { data: projects } = useQuery(myProjectsQuery)
  if (!projects) return null
  const count = projects.reduce(
    (sum, project) => sum + project.open_assigned,
    0
  )
  return (
    <span className='rounded-full bg-muted px-1.5 text-xs text-muted-foreground tabular-nums'>
      {count}
    </span>
  )
}

/** The home lists; the open tab lives in the URL (`?tab=`), Recommended when absent. */
export const HomeTabs = ({ view }: { view: HomeView }) => {
  const navigate = useNavigate()
  const search = (tab: HomeView) => ({
    tab: tab === 'recommended' ? undefined : tab,
  })
  return (
    <Tabs
      value={view}
      onValueChange={(tab) => tab && navigate({ to: '/', search: search(tab) })}
      className='grid gap-4'
    >
      <TabsList
        aria-label='Your work'
        className='flex flex-wrap gap-x-1 border-b'
      >
        {HOME_VIEWS.map((tab) => (
          <TabsTab
            key={tab}
            value={tab}
            render={<Link to='/' search={search(tab)} />}
            className={cn(
              '-mb-px flex h-11 shrink-0 items-center gap-1.5 border-b-2 border-transparent px-3 text-sm whitespace-nowrap text-muted-foreground outline-none hover:text-foreground focus-visible:ring-2 focus-visible:ring-ring',
              tab === view && 'border-primary font-medium text-foreground'
            )}
          >
            {VIEW_LABEL[tab]}
            {tab === 'assigned' && <AssignedCount />}
          </TabsTab>
        ))}
      </TabsList>
      <TabsPanel value={view}>
        <IssueList key={view} view={view} />
      </TabsPanel>
    </Tabs>
  )
}
